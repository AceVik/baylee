//! Hand and mana decisions use legal offers and printed properties. A private
//! scouting summary may adjust values without supplying actionable hidden ids.

use baylee_cards_dsl::{
    AbilityDef, CostPart, Effect, FaceDef, Filter, KeywordSet, ManaSource, ReplacementRule,
};
use baylee_client_core::decision::{hand, known_cards, resource_player};
use baylee_client_core::manaplan::{self, Converter, Source, Tap};
use baylee_core::ids::ObjectId;
use baylee_core::mana::{ManaColor, ManaCost, ManaPayment};
use baylee_core::preset::HoldUp;
use baylee_core::types::TypeSet;
use baylee_engine::choice::{LegalActions, PlayerAction};
use baylee_engine::engine::DecisionContext;
use baylee_view::{CardIdentity, PlayerView};

use crate::HeuristicAgent;

mod bury;
mod dig_deeper;
mod full_casts;
mod hand_or_target;
mod library_exile;
mod mana_effects;
mod split_finds;
mod x_exact;
mod x_targets;

pub(crate) use dig_deeper::pays as digs_deeper;
pub(crate) use full_casts::{pay_owed_full, pays_phyrexian_with_life};

#[cfg(test)]
use mana_effects::spell_mana_increase;
pub(crate) use mana_effects::{
    ability_mana_price, apply_triggered_mana_bonus, effective_activation_mana, less_delve,
    spell_price, taps_set_off_a_trigger,
};
use mana_effects::{tap_destroys_or_locks, tap_trigger_harm};

fn own_main_phase(view: &PlayerView) -> bool {
    view.is_active(view.seat)
        && view.stack.is_empty()
        && matches!(
            view.phase,
            baylee_view::Phase::FirstMain | baylee_view::Phase::SecondMain
        )
}

pub(crate) fn face(card: CardIdentity) -> Option<&'static FaceDef> {
    baylee_cards::by_index(card.index)?
        .faces
        .get(usize::from(card.face))
}

/// The mana value of the cheapest instant of at most three mana in `hand`,
/// the interaction a main phase keeps up; nought for none.
fn cheapest_answer(hand: &[baylee_view::HandObject]) -> u32 {
    hand.iter()
        .filter(|c| c.types.contains(TypeSet::INSTANT))
        .filter(|c| face(c.card).is_some_and(|f| f.mana_cost.cmc() <= 3))
        .map(|c| c.mana_value)
        .filter(|&v| v > 0)
        .min()
        .unwrap_or(0)
}

/// The mana value of the cheapest counterspell of at most three mana in
/// `hand`, a modal one included; nought for none. What a level that times
/// its instants keeps up ([`crate::AIProfile::INSTANT_TIMING`]).
fn cheapest_counter(hand: &[baylee_view::HandObject]) -> u32 {
    cheapest_held(hand, |spells| {
        spells.iter().any(|ability| match ability {
            AbilityDef::Spell { effects, .. } => {
                crate::timing::purpose(effects, 0) == crate::timing::Purpose::Counter
            }
            AbilityDef::ModalSpell { modes, .. } | AbilityDef::Modal { modes, .. } => {
                modes.iter().any(|m| m.effects.iter().any(counter))
            }
            _ => false,
        })
    })
}

/// The mana value of the cheapest combat trick of at most three mana in
/// `hand` ([`crate::timing::Purpose::Trick`]); nought for none.
fn cheapest_trick(hand: &[baylee_view::HandObject]) -> u32 {
    cheapest_held(hand, |spells| {
        crate::timing::cast_effects(spells).is_some_and(|effects| {
            matches!(
                crate::timing::purpose(effects, 0),
                crate::timing::Purpose::Trick(_)
            )
        })
    })
}

/// The mana value of the cheapest instant of at most three mana in `hand`
/// whose printed spell abilities `is` says yes to.
fn cheapest_held(hand: &[baylee_view::HandObject], is: impl Fn(&[AbilityDef]) -> bool) -> u32 {
    hand.iter()
        .filter(|c| c.types.contains(TypeSet::INSTANT))
        .filter(|c| face(c.card).is_some_and(|f| f.mana_cost.cmc() <= 3))
        .filter(|c| {
            baylee_cards::by_index(c.card.index)
                .is_some_and(|def| is(def.abilities_for_face(usize::from(c.card.face))))
        })
        .map(|c| c.mana_value)
        .filter(|&v| v > 0)
        .min()
        .unwrap_or(0)
}

fn printed_instant_speed(card: CardIdentity, face: &FaceDef) -> bool {
    face.types.contains(TypeSet::INSTANT)
        || baylee_cards::by_index(card.index).is_some_and(|definition| {
            definition
                .keywords_for_face(usize::from(card.face))
                .contains(KeywordSet::FLASH)
        })
}

fn has_instant_speed(card: CardIdentity, face: &FaceDef) -> bool {
    printed_instant_speed(card, face) || face.optional_cost_grants_flash
}

fn ordinary_cast_timing_open(view: &PlayerView, card: CardIdentity, face: &FaceDef) -> bool {
    baylee_client_core::timing::allows(view, face.types, printed_instant_speed(card, face))
}

/// The land face of a card held in hand, whichever side it is printed on.
///
/// A [`CardIdentity`] in hand names the face that is *up*, and for a modal
/// double-faced card that is the spell: Shatterskull Smashing is a sorcery
/// with a land on its back, and every reader that asked
/// `types.contains(LAND)` read it as a spell and nothing else. The engine
/// does not — `compute_legal` offers the land drop for a modal card's land
/// back (CR 712.9) — so the agent was refusing to count a card the engine
/// was already offering it.
///
/// The rule is the engine's rule, asked through the same function
/// (`CardDef::land_faces_from_hand`): a modal card's land back is a land
/// drop (CR 712.9) and a transforming card's is not, because in hand it has
/// only its front face's characteristics (CR 712.6a). An agent that
/// disagreed with the offer it is answering would count land drops the
/// engine will not make, or decline ones it is making.
pub(crate) fn land_face(card: CardIdentity) -> Option<&'static FaceDef> {
    let def = baylee_cards::by_index(card.index)?;
    def.land_faces_from_hand()
        .next()
        .and_then(|index| def.faces.get(index))
}

/// Whether `effect`, or an effect it runs, has a player discard.
fn discards(effect: &Effect) -> bool {
    if matches!(
        effect,
        Effect::DiscardForPlayers { .. }
            | Effect::DiscardAmountForPlayers { .. }
            | Effect::DiscardCount { .. }
            | Effect::DiscardEachOrDraw { .. }
    ) {
        return true;
    }
    let (then, otherwise) = effect.branches();
    then.iter().chain(otherwise).any(discards)
}

/// The `count` cards of `offered`, all in this seat's hand, it misses
/// least ([`crate::AIProfile::HAND_DISCARDS`]), worst first. A land past the
/// sixth the seat has, on the table and in hand together, goes first; then
/// the spell furthest out of reach of those lands, the cheaper of two as
/// far; and a land the seat still needs last. Before it a land was counted
/// against the lands in hand alone, and a spell by its mana value, so a
/// sweeper went before the eighth Mountain.
fn discard_least(view: &PlayerView, offered: &[ObjectId], count: usize) -> Vec<ObjectId> {
    let on_table = view
        .battlefield_of(view.seat)
        .filter(|o| o.types.contains(TypeSet::LAND))
        .count();
    let mut left: Vec<_> = hand(view)
        .iter()
        .filter(|card| offered.contains(&card.id))
        .collect();
    let mut lands = on_table + hand(view).iter().filter(|c| plays_as_land(c.card)).count();
    let mut result = Vec::with_capacity(count);
    for _ in 0..count.min(left.len()) {
        let worst = left
            .iter()
            .enumerate()
            .min_by_key(|(_, c)| {
                let value = if plays_as_land(c.card) {
                    if lands > 6 { -1000 } else { 2000 }
                } else {
                    let reach = u32::try_from(lands).unwrap_or(u32::MAX);
                    800 - i64::from(c.mana_value.saturating_sub(reach)) * 150
                };
                (value, c.mana_value, c.id)
            })
            .map_or(0, |(i, _)| i);
        let card = left.remove(worst);
        if plays_as_land(card.card) {
            lands = lands.saturating_sub(1);
        }
        result.push(card.id);
    }
    result
}

/// The colours the basic land types of a land face give it (CR 305.6).
fn typed_colours(land: &FaceDef) -> impl Iterator<Item = ManaColor> + '_ {
    land.subtypes.iter().filter_map(|&subtype| {
        let mut one = baylee_core::types::SubtypeSet::EMPTY;
        one.insert(subtype);
        manaplan::basic_land_color(&one)
    })
}

/// How much the seat's hand waits for the colours the land `id` would make
/// by its basic land types ([`crate::AIProfile::LAND_COLOURS`]): the
/// coloured symbols in the hand's costs of each such colour, over the lands
/// the seat already has of it, and far more for a colour it has no land of.
/// Zero for a card that is no land with a basic type, or whose colours the
/// hand asks for nowhere.
fn land_colour_need(view: &PlayerView, id: ObjectId) -> i64 {
    let Some(land) = identity(view, id).and_then(land_face) else {
        return 0;
    };
    let mut have = [0_i64; 6];
    for object in view.battlefield_of(view.seat) {
        if let Some(f) = object.card.and_then(land_face) {
            for colour in typed_colours(f) {
                have[colour.index()] += 1;
            }
        }
    }
    typed_colours(land)
        .map(|colour| {
            let wanted: i64 = view
                .hand
                .iter()
                .filter_map(|card| face(card.card))
                .filter(|f| !f.types.contains(TypeSet::LAND))
                .map(|f| {
                    i64::try_from(
                        f.mana_cost
                            .symbols()
                            .filter(|symbol| symbol.colors().intersects(color_set(colour)))
                            .count(),
                    )
                    .unwrap_or(0)
                })
                .sum();
            let owned = have[colour.index()];
            if wanted == 0 {
                0
            } else if owned == 0 {
                1000 + wanted
            } else {
                wanted * 100 / (1 + owned)
            }
        })
        .max()
        .unwrap_or(0)
}

/// Whether a card in hand can be played as a land at all.
pub(crate) fn plays_as_land(card: CardIdentity) -> bool {
    land_face(card).is_some()
}

/// Whether printed rules give a card dredge (CR 702.52a): the replacement
/// that works from the graveyard.
pub(crate) fn has_dredge(abilities: &[AbilityDef]) -> bool {
    abilities
        .iter()
        .any(|a| matches!(a, AbilityDef::Replacement(ReplacementRule::Dredge(_))))
}

/// Orders life-gain replacement sources so `+N` precedes `×M`, and both precede
/// complete replacements (`DrawsInstead` before `NoLifeInstead`).
pub(crate) fn life_gain_replacement_rank(abilities: &[AbilityDef]) -> u8 {
    let mut best = 4u8;
    for ability in abilities {
        let AbilityDef::Static(sa) = ability else {
            continue;
        };
        let r = match sa.modifier {
            baylee_cards_dsl::Modifier::ModifyLifeGain {
                op: baylee_cards_dsl::LifeGainOp::Add(1..),
                ..
            } => 0,
            baylee_cards_dsl::Modifier::ModifyLifeGain {
                op: baylee_cards_dsl::LifeGainOp::Multiply(2..),
                ..
            } => 1,
            baylee_cards_dsl::Modifier::LifeGainDrawsInstead { .. } => 2,
            baylee_cards_dsl::Modifier::LifeGainNoLifeInstead { .. }
            | baylee_cards_dsl::Modifier::ModifyLifeGain {
                op: baylee_cards_dsl::LifeGainOp::Multiply(0),
                ..
            } => 3,
            _ => 4,
        };
        best = best.min(r);
    }
    best
}

/// The answer to a replacement choice about a draw or life gain, or `None`
/// for any other prompt.
///
/// `Dredge` (CR 702.52a) is declined by every profile. The alternative is not
/// a draw at all: `card_value` prices the graveyard card that would come back
/// but not the N cards milled from this seat's own library, and the draw it
/// gives up is an unknown card worth nothing to that measure, so a comparison
/// would dredge nearly every time. Naming nothing is always legal (`min` is 0)
/// and loses no card; the `max <= 2` default of `act` would have named the
/// first one on the menu.
///
/// `DrawReplacement` (CR 616.1) names the first source on the menu that is no
/// dredge card, and the first of all when there is none. The engine lists
/// dredge cards first, so taking the head would dredge whenever Chains of
/// Mephistopheles or a Lamp is out too, after declining to dredge the same
/// draw when asked alone. The engine's order is fixed, which keeps the
/// answer deterministic.
fn replacement_answer(
    view: &PlayerView,
    options: &[ObjectId],
    prompt: baylee_engine::choice::ChoicePrompt,
) -> Option<Vec<ObjectId>> {
    use baylee_engine::choice::ChoicePrompt;
    match prompt {
        ChoicePrompt::Dredge => Some(Vec::new()),
        // Prefer `+N` before `×M`, and modifiers before complete replacements
        // (`DrawsInstead` over `NoLifeInstead`), falling back to stable order.
        ChoicePrompt::LifeGainReplacement => {
            let rank = |id: &ObjectId| -> u8 {
                identity(view, *id)
                    .and_then(|c| baylee_cards::by_index(c.index))
                    .map_or(2, |def| life_gain_replacement_rank(def.abilities))
            };
            Some(
                options
                    .iter()
                    .min_by_key(|id| rank(id))
                    .or_else(|| options.first())
                    .copied()
                    .into_iter()
                    .collect(),
            )
        }
        ChoicePrompt::DrawReplacement => {
            let dredges = |id: &ObjectId| {
                identity(view, *id)
                    .and_then(|card| baylee_cards::by_index(card.index))
                    .is_some_and(|def| has_dredge(def.abilities))
            };
            Some(
                options
                    .iter()
                    .find(|id| !dredges(id))
                    .or_else(|| options.first())
                    .copied()
                    .into_iter()
                    .collect(),
            )
        }
        _ => None,
    }
}

pub(crate) fn identity(view: &PlayerView, id: ObjectId) -> Option<CardIdentity> {
    known_cards(view)
        .find(|c| c.id == id)
        .map(|c| c.card)
        .or_else(|| view.object(id).and_then(|o| o.card))
}

/// The emerge an effect of this seat's gives the spell `face` makes, at its
/// mana cost (Xeketh, Herigast): the view names no grant, so any permanent
/// of the seat that prints one stands for it. Only the order of what is
/// sacrificed is read off this; the engine names what may be.
fn given_emerge(view: &PlayerView, face: &FaceDef) -> Option<baylee_cards_dsl::Emerge> {
    view.battlefield_of(resource_player(view))
        .filter_map(|permanent| permanent.card)
        .filter_map(|card| Some((baylee_cards::by_index(card.index)?, usize::from(card.face))))
        .flat_map(|(def, up)| def.abilities_for_face(up))
        .any(|ability| {
            matches!(
                ability,
                AbilityDef::Static(sa)
                    if matches!(sa.modifier, baylee_cards_dsl::Modifier::GrantEmergeCardManaCost)
            )
        })
        .then(|| baylee_cards_dsl::Emerge::creature(face.mana_cost))
}

/// Everything this seat could cast before any mana floats: its hand, its
/// commanders, and whatever the view says it has flashback for.
///
/// `LegalActions::castable` names a spell only once its price is already in
/// the pool, so a card the planner does not walk here is one it never taps
/// for. The graveyard was that card: Snapcaster Mage gave Opt flashback, and
/// Opt stayed where it was beside an untapped Island (#242).
fn own_casts(view: &PlayerView) -> impl Iterator<Item = ObjectId> + '_ {
    hand(view)
        .iter()
        .map(|c| c.id)
        .chain(
            view.command
                .get(usize::from(view.seat.get()))
                .into_iter()
                .flatten()
                .filter(|o| o.commander)
                .map(|o| o.id),
        )
        .chain(
            view.graveyards
                .iter()
                .flatten()
                .filter(|o| o.flashback.is_some())
                .map(|o| o.id),
        )
}

/// `SplitMix`'s integer finalizer: fixed arithmetic, not a platform hasher or a
/// process RNG. Noise is keyed by the offered object as well as the view.
fn mix(mut n: u64) -> u64 {
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ (n >> 31)
}

impl HeuristicAgent {
    /// Whether to reveal a drawn card for miracle (CR 702.94a, rules
    /// revision 1): exactly where the house would cast it when its trigger
    /// asks ([`Self::miracle`]), its printed miracle cost payable from the
    /// board the seat sees. A reveal it would not follow with the cast only
    /// shows the card. A granted miracle (Lorehold, the Historian's {2}) is
    /// one the view carries no cost for, and the house casts none of those.
    #[must_use]
    pub fn reveal_for_miracle(view: &PlayerView, id: ObjectId) -> bool {
        Self::miracle(view, id)
    }

    pub(crate) fn miracle(view: &PlayerView, id: ObjectId) -> bool {
        let Some(cost) = identity(view, id).and_then(face).and_then(|f| f.miracle) else {
            return false;
        };
        // Accepting opens a mana-only payment window when the floating pool
        // is short; the usual owed-payment planner taps the actual offer.
        can_pay(view, &cost.with_x(0))
    }

    pub(crate) fn madness(view: &PlayerView, id: ObjectId) -> bool {
        identity(view, id)
            .and_then(face)
            .and_then(|f| f.madness)
            .is_some_and(|cost| Self::takes_madness_cost(view, &cost))
    }

    /// Whether this seat pays a madness `cost`. Apart from [`Self::madness`]
    /// because no card of the pool prints a madness cost with life in it, so
    /// the half that reads life can only be asked with a cost in hand.
    pub(crate) fn takes_madness_cost(view: &PlayerView, cost: &baylee_cards_dsl::Cost) -> bool {
        // The engine has already checked the non-mana parts and legal modes.
        // Life uses the same reserve as an activation, and the usual payment
        // planner can tap sources for the remaining cost.
        crate::activate::life_ok(view, cost) && can_pay(view, &cost.mana.with_x(0))
    }

    /// One target's share of damage this seat divides (CR 601.2d): what
    /// finishes an opponent's creature or planeswalker — its toughness less
    /// the damage already marked on it, or its loyalty — within the
    /// question's bounds, and the least to anything else, which leaves the
    /// most for the targets still to come.
    pub(crate) fn damage_share(
        &self,
        view: &PlayerView,
        target: ObjectId,
        min: u32,
        max: u32,
    ) -> u32 {
        let Some(o) = view.object(target) else {
            return min;
        };
        if !self.hostile(o.controller, view.seat) {
            return min;
        }
        let need = crate::tactics::damage_to_finish(o);
        u32::try_from(need).unwrap_or(0).clamp(min, max)
    }

    /// One permanent's share of a counter division (`CR 601.2d`): lethal
    /// `-X/-Y` counters on an opponent's permanent, a single counter per
    /// target for stun, finality, shield, and keyword counters, and the largest
    /// legal share for additive beneficial counters (`+1/+1`, loyalty, charge,
    /// level, energy) on our highest-ranked permanent.
    pub(crate) fn counter_share(
        &self,
        view: &PlayerView,
        target: ObjectId,
        kind: baylee_cards_dsl::CounterKind,
        min: u32,
        max: u32,
    ) -> u32 {
        use baylee_cards_dsl::CounterKind as K;
        let Some(o) = view.object(target) else {
            return min;
        };
        let hostile = self.hostile(o.controller, view.seat);
        match kind {
            K::Minus { toughness, .. } => {
                if !hostile {
                    return min;
                }
                if toughness == 0 {
                    return max;
                }
                let left = i32::from(o.toughness.unwrap_or(0));
                if left <= 0 {
                    return min;
                }
                let unit = i32::from(toughness);
                u32::try_from((left + unit - 1) / unit)
                    .unwrap_or(max)
                    .clamp(min, max)
            }
            K::Stun | K::Finality | K::Poison | K::Rad => {
                if hostile {
                    1u32.clamp(min, max)
                } else {
                    min
                }
            }
            K::Lifelink
            | K::Deathtouch
            | K::Flying
            | K::Indestructible
            | K::FirstStrike
            | K::DoubleStrike
            | K::Haste
            | K::Hexproof
            | K::Menace
            | K::Reach
            | K::Trample
            | K::Vigilance
            | K::Hone
            | K::Shadow
            | K::Shield => {
                if hostile {
                    min
                } else {
                    1u32.clamp(min, max)
                }
            }
            K::Plus { .. }
            | K::Loyalty
            | K::Charge
            | K::Level
            | K::Energy
            | K::Time
            | K::Lore
            | K::Bore
            | K::Defense
            | K::Custom(_) => {
                if hostile {
                    min
                } else {
                    max
                }
            }
        }
    }

    /// One creature's share of a combat damage division this seat makes:
    /// [`Self::damage_share`], except that from a source with deathtouch
    /// one is lethal ("any nonzero amount of combat damage assigned to a
    /// creature by a source with deathtouch is considered to be lethal
    /// damage", CR 702.2c), which leaves the most for the creatures still
    /// to come.
    pub(crate) fn combat_share(
        &self,
        view: &PlayerView,
        source: ObjectId,
        recipient: ObjectId,
        min: u32,
        max: u32,
    ) -> u32 {
        let touch = view
            .object(source)
            .is_some_and(|o| o.keywords & KeywordSet::DEATHTOUCH.bits() != 0);
        let hostile = view
            .object(recipient)
            .is_some_and(|o| self.hostile(o.controller, view.seat));
        if touch && hostile {
            return 1u32.clamp(min, max);
        }
        self.damage_share(view, recipient, min, max)
    }

    pub(crate) fn number(
        &self,
        view: &PlayerView,
        min: u32,
        max: u32,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> u32 {
        let Some(seat) = view.seat(resource_player(view)) else {
            return min;
        };
        if let Some(x) = self.announced_loyalty_x(view, max, context) {
            return x.clamp(min, max);
        }
        if context.life_x {
            // Pay the smallest amount giving the best exchange; preserving
            // life and friendly creatures matters more than maximizing X.
            return (min..=max.min(u32::try_from(seat.life.saturating_sub(1)).unwrap_or(0)))
                .max_by_key(|&x| (self.life_sweep_value(view, x), std::cmp::Reverse(x)))
                .unwrap_or(min);
        }
        let library = seat.library_count;
        let lower = Self::largest_x(view, min, max, context, |x| {
            crate::tactics::meaning(context.effects, x).draws(view) < library
        });
        // A sweep is sized to what it gains, not to the mana there is
        // ([`crate::AIProfile::SIZED_SWEEPS`]).
        if self.profile.plays(crate::AIProfile::SIZED_SWEEPS)
            && context.whole_spell
            && lower > min
            && let Some((_, x)) = self.best_sweep_x(
                view,
                context.source,
                context.effects,
                min,
                lower.min(min.saturating_add(SWEEP_X_READ)),
            )
        {
            return x;
        }
        if let (Some(source), Some(printed)) = (context.source, context.printed)
            && context.whole_spell
            && let Some(values) = self.exact_x_values(view, source, printed.card(), printed.face())
        {
            return values
                .into_iter()
                .filter(|&x| x >= min && x <= lower)
                .max()
                .unwrap_or(min);
        }
        lower
    }

    /// The largest X from `min` to `max` the resource player's mana pays
    /// for the cost `context` names, among those `allowed` keeps; `min`
    /// where the cost has no X. `allowed` is monotone the way affordability
    /// is: a draw that is safe at X is safe below it.
    pub(crate) fn largest_x(
        view: &PlayerView,
        min: u32,
        max: u32,
        context: &baylee_engine::engine::DecisionContext<'_>,
        allowed: impl Fn(u32) -> bool,
    ) -> u32 {
        let Some(seat) = view.seat(resource_player(view)) else {
            return min;
        };
        let Some(cost) = context
            .cost
            .filter(baylee_core::mana::ManaCost::has_variable)
        else {
            return min;
        };
        let sources = if context.cast_mode == Some(baylee_engine::choice::CastModeKind::Miracle)
            || context.alternative_cost == Some(baylee_engine::choice::CastModeKind::Madness)
        {
            remaining_sources(view)
        } else {
            Vec::new()
        };
        // X menus may span the full u32 domain while mana is made later.
        // Affordability and the safe draw bound are monotone: find the greatest
        // affordable answer in at most 32 probes, never one probe per mana.
        // The planner pays one unit per floating mana and per mana a source
        // makes, so no X above their sum is affordable, and the search starts
        // there: a probe at an open menu's 2^31 would have it spell out two
        // billion generic needs, one by one, which is a hang and not a probe.
        let reachable = seat
            .mana_pool
            .total()
            .saturating_add(sources.iter().map(|s| u64::from(s.amount)).sum::<u64>());
        let mut lower = min;
        let mut upper = max
            .min(context.x_targets.unwrap_or(max))
            .min(u32::try_from(reachable).unwrap_or(u32::MAX));
        while lower < upper {
            let x = lower + (upper - lower).div_ceil(2);
            if manaplan::plan_frozen(&cost.with_x(x), &seat.mana_pool, &sources).is_some()
                && allowed(x)
            {
                lower = x;
            } else {
                upper = x - 1;
            }
        }
        lower
    }

    fn life_sweep_value(&self, view: &PlayerView, x: u32) -> i64 {
        let material: i64 = view
            .battlefield
            .iter()
            .filter(|o| {
                o.types.contains(TypeSet::CREATURE)
                    && o.toughness.is_some_and(|t| i64::from(t) <= i64::from(x))
            })
            .map(|o| {
                crate::tactics::material(o)
                    * if self.hostile(o.controller, view.seat) {
                        1
                    } else {
                        -1
                    }
            })
            .sum();
        material - i64::from(x) * 60
    }

    pub(crate) fn noise(&self, view: &PlayerView, id: ObjectId) -> i64 {
        let width = u64::from(self.profile.noise_milli().min(10_000));
        if width == 0 {
            return 0;
        }
        let seed = self.seed ^ view.seq ^ (u64::from(id.slot()) << 16) ^ u64::from(view.seat.get());
        i64::try_from(mix(seed) % (2 * width + 1)).unwrap_or(0) - i64::try_from(width).unwrap_or(0)
    }

    /// Whether a level that peeks keeps this hand, reading the draws it is
    /// told (`Strategy::own_draws`, [`crate::AIProfile::SEER_DRAWS`]):
    /// `None` for every other level, or when nothing was told.
    ///
    /// A hand with `lands` lands is kept when its land drops are made by the
    /// draws it will see: two lands by its second turn, three by its third
    /// (a seat on the play draws first in its second turn, CR 103.8a), at
    /// least one land in hand, two spells or more, and no more than six lands
    /// among the hand and the three draws. A two-lander whose next draws are
    /// spells is thrown back, and a one-lander whose next draws are lands is
    /// kept.
    fn keep_with_known_draws(&self, view: &PlayerView, lands: usize) -> Option<bool> {
        if !self.profile.peeks() || !self.profile.plays(crate::AIProfile::SEER_DRAWS) {
            return None;
        }
        let draws = self.strategy.own_draws;
        if draws.iter().any(Option::is_none) {
            return None;
        }
        let drawn = |n: usize| draws.iter().take(n).filter(|d| **d == Some(true)).count();
        let on_the_play = view.is_active(view.seat);
        let by_turn = |turn: usize| lands + drawn(if on_the_play { turn - 1 } else { turn });
        let spells = view.hand.len() - lands;
        Some(
            lands >= 1
                && by_turn(2) >= 2
                && by_turn(3) >= 3
                && spells >= 2
                && lands + drawn(3) <= 6,
        )
    }

    pub(crate) fn mulligan(&self, view: &PlayerView, taken: u8, free: bool) -> PlayerAction {
        let skill = self.profile.card_skill();
        // Four cards can still play; repeatedly demanding an ideal seven
        // would mulligan a land-light deck to zero.
        let limit = if free { 4 } else { 3 };
        if skill == 0 || taken >= limit || view.hand.len() < 5 {
            return PlayerAction::MulliganKeep;
        }
        let lands = view.hand.iter().filter(|c| plays_as_land(c.card)).count();
        if self.profile.plays(crate::AIProfile::TABLE_MODES) {
            let in_play = view
                .battlefield_of(view.seat)
                .filter(|o| o.types.contains(baylee_core::types::TypeSet::LAND))
                .count();
            if in_play >= 3 {
                return if view.hand.len() - lands >= 2 {
                    PlayerAction::MulliganKeep
                } else {
                    PlayerAction::MulliganTake
                };
            }
        }
        if let Some(keep) = self.keep_with_known_draws(view, lands) {
            return if keep {
                PlayerAction::MulliganKeep
            } else {
                PlayerAction::MulliganTake
            };
        }
        let balance = (2..=5).contains(&lands);
        let curve = skill < 2
            || view.hand.iter().any(|card| {
                !plays_as_land(card.card)
                    && card.mana_value <= 3
                    && face(card.card).is_some_and(|f| {
                        let colors = view.hand.iter().filter_map(|c| land_face(c.card)).fold(
                            baylee_core::color::ColorSet::EMPTY,
                            |colors, land| {
                                let mut subtypes = baylee_core::types::SubtypeSet::EMPTY;
                                for &subtype in land.subtypes {
                                    subtypes.insert(subtype);
                                }
                                let color = manaplan::basic_land_color(&subtypes);
                                color.map_or(colors, |color| colors.union(color_set(color)))
                            },
                        );
                        // Nonbasic colour sources may need board context. Do not
                        // reject an otherwise playable hand on an unknown colour.
                        f.mana_cost.colors().is_empty()
                            || f.mana_cost.colors().intersects(colors)
                            || view
                                .hand
                                .iter()
                                .any(|c| land_face(c.card).is_some_and(|l| l.subtypes.is_empty()))
                    })
            });
        if balance && (curve || taken >= 2) {
            PlayerAction::MulliganKeep
        } else {
            PlayerAction::MulliganTake
        }
    }

    pub(crate) fn discard(&self, view: &PlayerView, count: usize) -> Vec<ObjectId> {
        if self.profile.card_skill() == 0 {
            return crate::costliest(view, count);
        }
        if self.profile.plays(crate::AIProfile::HAND_DISCARDS) {
            let offered: Vec<ObjectId> = hand(view).iter().map(|card| card.id).collect();
            return discard_least(view, &offered, count);
        }
        let mut hand: Vec<_> = hand(view).iter().collect();
        let mut lands = hand.iter().filter(|c| plays_as_land(c.card)).count();
        let mut result = Vec::with_capacity(count);
        for _ in 0..count.min(hand.len()) {
            let worst = hand
                .iter()
                .enumerate()
                .min_by_key(|(_, c)| {
                    let value = if plays_as_land(c.card) {
                        if lands > 3 { -1000 } else { 2000 }
                    } else {
                        700 - i64::from(c.mana_value) * 100
                    };
                    (value, c.id)
                })
                .map_or(0, |(i, _)| i);
            let card = hand.remove(worst);
            if plays_as_land(card.card) {
                lands = lands.saturating_sub(1);
            }
            result.push(card.id);
        }
        result
    }

    /// The cards to give up where an effect has this seat discard exactly so
    /// many from its own hand ([`crate::AIProfile::HAND_DISCARDS`]). Under
    /// rules revision 0 the engine asks a spell's or an ability's discard as
    /// a plain choice, and the effect says what it is; from revision 1 the
    /// question does, which [`crate::AIProfile::FULL_DISCARDS`] reads. `None`
    /// for every other question, and below the skill that reads cards.
    pub(crate) fn forced_discard(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        (min, max): (u8, u8),
        prompt: baylee_engine::choice::ChoicePrompt,
        effects: &[Effect],
    ) -> Option<Vec<ObjectId>> {
        use baylee_engine::choice::ChoicePrompt;
        let is_discard = match prompt {
            ChoicePrompt::Generic => effects.iter().any(discards),
            ChoicePrompt::Discard => self.profile.plays(crate::AIProfile::FULL_DISCARDS),
            _ => false,
        };
        if !self.profile.plays(crate::AIProfile::HAND_DISCARDS)
            || self.profile.card_skill() == 0
            || min == 0
            || min != max
            || !is_discard
        {
            return None;
        }
        let held = hand(view);
        options
            .iter()
            .all(|id| held.iter().any(|card| card.id == *id))
            .then(|| discard_least(view, options, usize::from(min)))
    }

    fn best_offered_cards(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        max: u8,
    ) -> Vec<ObjectId> {
        let mut ranked = options.to_vec();
        if self.profile.card_skill() >= 2 {
            let value = Self::card_value(view);
            ranked.sort_by_key(|id| (std::cmp::Reverse(value(id)), *id));
        } else {
            ranked.sort_unstable();
        }
        ranked.truncate(usize::from(max));
        ranked
    }

    fn automatic_card_answer(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        min: u8,
        max: u8,
        prompt: baylee_engine::choice::ChoicePrompt,
    ) -> Option<Vec<ObjectId>> {
        // Revealing keeps the card in hand and pays the land's entry price or adds Amplify counters.
        if matches!(
            prompt,
            baylee_engine::choice::ChoicePrompt::RevealOrEnterTapped
                | baylee_engine::choice::ChoicePrompt::Amplify
        ) {
            let mut ranked = options.to_vec();
            ranked.sort_unstable();
            ranked.truncate(usize::from(max));
            return Some(ranked);
        }
        let forced_discard = (prompt == baylee_engine::choice::ChoicePrompt::LookAtHand && max > 0)
            .then(|| self.best_offered_cards(view, options, min));
        replacement_answer(view, options, prompt).or(forced_discard)
    }

    fn cost_sacrifice_answer(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        min: u8,
        max: u8,
    ) -> Vec<ObjectId> {
        let mut ranked = options.to_vec();
        if let Some(emerge) = view
            .casting
            .and_then(|c| identity(view, c))
            .and_then(face)
            .and_then(|f| f.emerge.or_else(|| given_emerge(view, f)))
            && let Some(seat) = view.seat(resource_player(view))
        {
            let untapped_mana = view
                .battlefield_of(seat.player)
                .filter(|o| {
                    !o.status.contains(baylee_view::ObjectStatus::TAPPED)
                        && (o.types.contains(TypeSet::LAND) || o.board_mana.is_some())
                })
                .count() as u64;
            let avail = seat.mana_pool.total() + untapped_mana;
            ranked.sort_by_key(|id| {
                let Some(o) = view.object(*id) else {
                    return (true, 0_i64, *id);
                };
                let remaining = u64::from(emerge.cost.with_less_generic(o.mana_value).cmc());
                let short = remaining > avail;
                let net = self.given_up(view, o) - i64::from(o.mana_value) * 40;
                (short, net, *id)
            });
        } else {
            ranked.sort_by_key(|id| (view.object(*id).map_or(0, |o| self.given_up(view, o)), *id));
        }
        ranked.truncate(usize::from(min.max(1).min(max)));
        ranked
    }

    #[allow(clippy::too_many_lines)]
    pub(crate) fn select_cards(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        min: u8,
        max: u8,
        prompt: baylee_engine::choice::ChoicePrompt,
        context: &DecisionContext<'_>,
    ) -> Option<Vec<ObjectId>> {
        use baylee_engine::choice::ChoicePrompt;
        if prompt == ChoicePrompt::Generic
            && min == 1
            && max == 1
            && let Some(answer) = library_exile::choose(self, view, options, context)
        {
            return Some(answer);
        }
        if prompt == ChoicePrompt::Generic
            && max > 0
            && let Some(answer) = hand_or_target::choose(self, view, options, context)
        {
            return Some(answer);
        }
        if prompt == ChoicePrompt::Generic
            && max > 0
            && let Some(answer) = library_exile::take_to_play(view, options, min, max, context)
        {
            return Some(answer);
        }
        if max > 0
            && self.profile.plays(crate::AIProfile::SPLIT_FINDS)
            && let Some(answer) = split_finds::choose(view, options, min, max, context)
        {
            return Some(answer);
        }
        // Ahead of the skill gate as well: neither draw question is a judgement.
        // A private inspection with a nonzero count is a forced discard, not an
        // acknowledgement; take the best cards for that opponent. Pure inspection
        // has min == max == 0 and falls through.
        if let Some(answer) = self.automatic_card_answer(view, options, min, max, prompt) {
            return Some(answer);
        }
        // Ahead of the gate as well: a revealed card put into the hand is a
        // card, and one left goes to the bottom of the library. The best of
        // them when this profile reads cards, the first otherwise — never
        // the `min` of zero.
        if matches!(
            prompt,
            ChoicePrompt::OneOfType { .. }
                | ChoicePrompt::CastFaceDown { .. }
                | ChoicePrompt::CommandCard
        ) {
            return Some(self.best_offered_cards(view, options, max));
        }
        // A price paid with permanents is paid with the ones worth least on
        // this board, by the measure that priced the activation
        // (`worth::given_up`): Recurring Nightmare is taken for
        // "my weakest creature", and a payment that sacrificed by card worth
        // — flat for every creature once the lands are there — gave up
        // whichever the handles put first. Ahead of the gate, as crew is:
        // it is a price the seat already chose to pay.
        if let ChoicePrompt::SacrificeFor { player } = prompt {
            return Some(self.sacrifice_for_answer(view, options, min, player));
        }
        if prompt == ChoicePrompt::CostSacrifice
            && options
                .iter()
                .all(|id| view.battlefield.iter().any(|o| o.id == *id))
        {
            return Some(self.cost_sacrifice_answer(view, options, min, max));
        }
        if prompt == ChoicePrompt::KeepPermanents
            && min == 1
            && max == 1
            && let Some(answer) = self.keep_one_of_each_answer(view, options, context)
        {
            return Some(answer);
        }
        if matches!(
            prompt,
            ChoicePrompt::Keep
                | ChoicePrompt::KeepLands
                | ChoicePrompt::KeepCreatures
                | ChoicePrompt::KeepPermanents
        ) {
            return Some(self.keep_permanents(view, options, max));
        }
        if let ChoicePrompt::NewHost { aura } = prompt {
            return Some(self.move_attachment_answer(view, options, min, max, Some(aura), context));
        }
        if prompt == ChoicePrompt::Generic
            && max > 0
            && context
                .effects
                .iter()
                .any(|e| matches!(e, baylee_cards_dsl::Effect::MoveAttachment { .. }))
        {
            return Some(self.move_attachment_answer(view, options, min, max, None, context));
        }
        if prompt == ChoicePrompt::Generic
            && max > 0
            && context
                .effects
                .iter()
                .any(|e| matches!(e, baylee_cards_dsl::Effect::AttachChosen { .. }))
        {
            return Some(self.attach_chosen_answer(view, options, min, max, context));
        }
        if prompt == ChoicePrompt::Generic
            && max > 0
            && context.effects.iter().any(|e| {
                matches!(
                    e,
                    baylee_cards_dsl::Effect::PutOntoBattlefieldAttached { .. }
                        | baylee_cards_dsl::Effect::CreateTokenAttached { .. }
                )
            })
        {
            return Some(self.move_attachment_answer(view, options, min, max, None, context));
        }
        if prompt == ChoicePrompt::Generic
            && max > 0
            && context.effects.iter().any(|e| {
                matches!(
                    e,
                    baylee_cards_dsl::Effect::PeekAndReveal {
                        picked: baylee_cards_dsl::PeekPickDest::Exile,
                        rest: baylee_cards_dsl::PeekRestDest::Hand,
                        if_picked,
                        ..
                    } if if_picked
                        .iter()
                        .any(|inner| matches!(inner, baylee_cards_dsl::Effect::Plot { .. }))
                )
            })
        {
            let mut ranked = options.to_vec();
            ranked.sort_by_key(|id| {
                (
                    std::cmp::Reverse(view.object(*id).map_or(0, |o| o.mana_value)),
                    *id,
                )
            });
            ranked.truncate(usize::from(max));
            return Some(ranked);
        }
        if prompt == ChoicePrompt::Generic
            && max > 0
            && context
                .effects
                .iter()
                .any(|e| matches!(e, baylee_cards_dsl::Effect::SoulbondPair { .. }))
        {
            let mut ranked = options.to_vec();
            ranked.sort_by_key(|id| {
                (
                    std::cmp::Reverse(
                        view.object(*id)
                            .map_or(0, |o| Self::permanent_worth(view, o)),
                    ),
                    *id,
                )
            });
            ranked.truncate(usize::from(max));
            return Some(ranked);
        }
        if self.profile.card_skill() < 2 {
            return None;
        }
        let value = Self::card_value(view);
        let mut ranked = options.to_vec();
        let count = match prompt {
            // A price paid with cards in exile: the one that helps its owner
            // least where it goes.
            ChoicePrompt::PutIntoGraveyard if Self::all_in_exile(view, options) => {
                ranked.sort_by_key(|id| (value(id), *id));
                usize::from(min.max(1).min(max))
            }
            ChoicePrompt::PlayFromExile
                if crate::worth::price_copies::cast_free(context.effects) =>
            {
                crate::worth::price_copies::dearest_first(view, &mut ranked);
                usize::from(max)
            }
            // "Put it into your hand or graveyard": the hand, unless the card
            // is worth more buried.
            ChoicePrompt::PutIntoHand
                if baylee_client_core::interaction::left_to_graveyard(view, view.seat, options) =>
            {
                let buried = |id: &ObjectId| self.better_buried(view, *id);
                ranked.sort_by_cached_key(|id| (buried(id), std::cmp::Reverse(value(id)), *id));
                let kept = ranked.iter().filter(|id| !buried(id)).count();
                kept.max(usize::from(min)).min(usize::from(max))
            }
            ChoicePrompt::SearchLibrary
            | ChoicePrompt::SearchLibraryOrGraveyard
            | ChoicePrompt::SearchLibraryTappedAndHand
            | ChoicePrompt::Wish
            | ChoicePrompt::PutIntoHand
            | ChoicePrompt::PlayFromExile
            | ChoicePrompt::PutOntoBattlefield
            | ChoicePrompt::ManifestDread
            | ChoicePrompt::PutIntoGraveyard => {
                if self.profile.plays(crate::AIProfile::LAND_COLOURS)
                    && prompt != ChoicePrompt::PutIntoGraveyard
                {
                    // Of lands worth the same, the one whose colour the hand
                    // waits for.
                    ranked.sort_by_cached_key(|id| {
                        (
                            std::cmp::Reverse(value(id)),
                            std::cmp::Reverse(land_colour_need(view, *id)),
                            *id,
                        )
                    });
                } else {
                    ranked.sort_by_key(|id| (std::cmp::Reverse(value(id)), *id));
                }
                usize::from(max)
            }
            ChoicePrompt::FromGraveyard => {
                self.sort_graveyard_choices(view, &mut ranked, &value);
                usize::from(max)
            }
            // A price, paid with the least valuable card on the menu — and
            // paid at all, which `min` would not do: "… unless you sacrifice
            // a creature" asks with `min: 0` because naming nothing *is* the
            // refusal, and an agent answering `min` there lost the permanent
            // the price was protecting, every time and silently. An
            // activation asks with `min: 1`, where this is the same answer.
            ChoicePrompt::CostSacrifice
            | ChoicePrompt::CostDiscard
            | ChoicePrompt::CostExile
            | ChoicePrompt::CostRemoveCounter => {
                Self::sort_cost_price(view, prompt, &mut ranked, &value);
                if crate::worth::price_copies::cast_free(context.effects) {
                    crate::worth::price_copies::dearest_first(view, &mut ranked);
                }
                usize::from(min.max(1).min(max))
            }
            // A rummage: one card, the least valuable, goes for a fresh one.
            // Declining is always legal, and an agent that answered `min`
            // here would never have used the ability at all. "Discard one or
            // more cards" is answered with no fewer than it asks for; exactly
            // so many are `forced_discard`'s.
            ChoicePrompt::Discard => {
                ranked.sort_by_key(|id| (value(id), *id));
                let demanded = if self.profile.plays(crate::AIProfile::FULL_DISCARDS) {
                    min
                } else {
                    0
                };
                usize::from(max.min(1).max(demanded))
            }
            // Separating an opponent's revealed cards (Fact or Fiction):
            // the most valuable card alone. Whichever pile they take, they
            // give up either it or the rest.
            ChoicePrompt::FirstPile => {
                let on_board = !ranked.is_empty()
                    && ranked
                        .iter()
                        .all(|id| view.battlefield.iter().any(|b| b.id == *id));
                if on_board {
                    ranked.sort_by_key(|id| {
                        let w = view
                            .battlefield
                            .iter()
                            .find(|b| b.id == *id)
                            .map_or(0, |o| Self::permanent_worth(view, o));
                        (std::cmp::Reverse(w), *id)
                    });
                } else {
                    ranked.sort_by_key(|id| (std::cmp::Reverse(value(id)), *id));
                }
                usize::from(max.min(1))
            }
            // Not a price: `Effect::PutFromHandOnTop` asks with
            // `min == max`, so `min` is the whole answer.
            // Looked at, and to be drawn next: the best cards, all of them.
            ChoicePrompt::PutBackOnTop
                if context.effects.iter().any(|e| {
                    matches!(
                        e,
                        baylee_cards_dsl::Effect::PeekAndReveal {
                            picked: baylee_cards_dsl::PeekPickDest::TopOfLibrary,
                            ..
                        }
                    )
                }) =>
            {
                ranked.sort_by_key(|id| (std::cmp::Reverse(value(id)), *id));
                usize::from(max)
            }
            ChoicePrompt::PutBackOnTop | ChoicePrompt::PutOnBottom => {
                ranked.sort_by_key(|id| (value(id), *id));
                // "... unless you put a card from your graveyard on the bottom
                // of your library" is a price, and refused with nothing.
                let me = usize::from(resource_player(view).get());
                let price = prompt == ChoicePrompt::PutOnBottom
                    && min == 0
                    && view.graveyards.get(me).is_some_and(|yard| {
                        ranked.iter().all(|id| yard.iter().any(|o| o.id == *id))
                    });
                usize::from(if price { max.min(1) } else { min })
            }
            ChoicePrompt::Devour { factor } => {
                ranked.sort_by_key(|id| {
                    (
                        view.object(*id)
                            .map_or(0, |o| Self::permanent_worth(view, o)),
                        *id,
                    )
                });
                let cap = usize::from(max).min(ranked.len());
                let zero_toughness = view
                    .casting
                    .and_then(|c| identity(view, c))
                    .and_then(face)
                    .is_some_and(|f| f.toughness == Some(0));
                if factor == 0 {
                    let mut best_k = usize::from(zero_toughness && cap > 0);
                    let mut sac_stats = 0_i32;
                    for (idx, &id) in ranked.iter().take(cap).enumerate() {
                        let k = idx + 1;
                        let pt = view.object(id).map_or(0, |o| {
                            i32::from(o.power.unwrap_or(0).max(0))
                                + i32::from(o.toughness.unwrap_or(0).max(0))
                        });
                        sac_stats += pt;
                        let gained = 2 * i32::try_from(k * k).unwrap_or(i32::MAX / 2);
                        if gained > sac_stats {
                            best_k = k;
                        }
                    }
                    best_k
                } else {
                    let gain_per = 2 * i32::from(factor);
                    ranked.retain(|&id| {
                        view.object(id).is_some_and(|o| {
                            i32::from(o.power.unwrap_or(0).max(0))
                                + i32::from(o.toughness.unwrap_or(0).max(0))
                                < gain_per
                        })
                    });
                    if ranked.is_empty() && zero_toughness && !options.is_empty() {
                        let mut fallback = options.to_vec();
                        fallback.sort_by_key(|id| {
                            (
                                view.object(*id)
                                    .map_or(0, |o| Self::permanent_worth(view, o)),
                                *id,
                            )
                        });
                        ranked = fallback;
                        1.min(usize::from(max))
                    } else {
                        ranked.len().min(usize::from(max))
                    }
                }
            }
            ChoicePrompt::ChooseRingBearer => {
                ranked.sort_by_key(|id| (std::cmp::Reverse(ring_bearer_score(view, *id)), *id));
                usize::from(min.max(1).min(max))
            }
            ChoicePrompt::Splice => Self::splice_picks(view, context, &mut ranked, min, max),
            ChoicePrompt::CipherEncode => Self::cipher_encode_picks(view, &mut ranked, max),
            ChoicePrompt::Champion => Self::champion_picks(view, &mut ranked, max),
            _ => return None,
        };
        ranked.truncate(count);
        Some(ranked)
    }

    fn all_in_exile(view: &PlayerView, options: &[ObjectId]) -> bool {
        !options.is_empty()
            && options
                .iter()
                .all(|id| view.exile.iter().flatten().any(|o| o.id == *id))
    }

    fn sort_cost_price(
        view: &PlayerView,
        prompt: baylee_engine::choice::ChoicePrompt,
        ranked: &mut [ObjectId],
        value: impl Fn(&ObjectId) -> i64,
    ) {
        if prompt == baylee_engine::choice::ChoicePrompt::CostExile {
            let on_board = |id: ObjectId| u8::from(view.battlefield.iter().any(|o| o.id == id));
            ranked.sort_by_key(|id| (on_board(*id), value(id), *id));
        } else {
            ranked.sort_by_key(|id| (value(id), *id));
        }
    }

    fn sacrifice_for_answer(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        min: u8,
        player: baylee_core::ids::PlayerId,
    ) -> Vec<ObjectId> {
        let mut ranked = options.to_vec();
        ranked.sort_by_key(|id| {
            let value = view.object(*id).map_or(0, |o| self.given_up(view, o));
            (
                if self.hostile(player, view.seat) {
                    -value
                } else {
                    value
                },
                *id,
            )
        });
        if min == 0 && !self.hostile(player, view.seat) {
            let has_exploit_payoff = view.battlefield_of(view.seat).any(|o| {
                crate::activate::printed_list(o).iter().any(|ab| {
                    matches!(
                        ab,
                        baylee_cards_dsl::AbilityDef::Triggered {
                            trigger: baylee_cards_dsl::Trigger::Exploited { .. },
                            ..
                        } | baylee_cards_dsl::AbilityDef::ModalTriggered {
                            trigger: baylee_cards_dsl::Trigger::Exploited { .. },
                            ..
                        }
                    )
                })
            });
            if has_exploit_payoff
                && let Some(&best) = ranked.first()
                && view
                    .object(best)
                    .is_some_and(|o| self.given_up(view, o) < 300)
            {
                return vec![best];
            }
        }
        ranked.truncate(usize::from(min));
        ranked
    }

    /// Answers one category of a keep-one-of-each effect by the value of the
    /// complete retained set. The menu identifies its category only when its
    /// legal objects are unique to that category; an ambiguous menu retains
    /// the ordinary deterministic fallback rather than guessing.
    fn keep_one_of_each_answer(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        context: &DecisionContext<'_>,
    ) -> Option<Vec<ObjectId>> {
        let mut effects = context.effects.iter().filter_map(|effect| match effect {
            Effect::KeepOneOfEachAndSacrificeRest { filters } => Some((*filters, &Filter::Any)),
            Effect::KeepOneOfEachAndSacrificeRestMatching { filters, rest } => {
                Some((*filters, *rest))
            }
            _ => None,
        });
        let (filters, rest) = effects.next()?;
        if effects.next().is_some() {
            return None;
        }
        let controlled: Vec<_> = view
            .battlefield_of(view.seat)
            .filter(|object| {
                self.filter_matches(
                    rest,
                    view,
                    object,
                    baylee_cards_dsl::ZoneRef::Battlefield,
                    context.source,
                ) != Some(false)
            })
            .collect();
        let offered: std::collections::BTreeSet<_> = options.iter().copied().collect();
        let mut categories = filters.iter().enumerate().filter(|(_, filter)| {
            let matching: std::collections::BTreeSet<_> = controlled
                .iter()
                .filter(|object| {
                    self.filter_matches(
                        filter,
                        view,
                        object,
                        baylee_cards_dsl::ZoneRef::Battlefield,
                        context.source,
                    ) != Some(false)
                })
                .map(|object| object.id)
                .collect();
            matching == offered
        });
        let (current, _) = categories.next()?;
        if categories.next().is_some() {
            return None;
        }

        let mut best: Option<(ObjectId, i64)> = None;
        for option in options {
            let (_, worth) = self.best_keep_one_of_each(
                view,
                context.source,
                filters,
                &controlled,
                Some((current, *option)),
            )?;
            if best.is_none_or(|(_, best_worth)| worth > best_worth) {
                best = Some((*option, worth));
            }
        }
        best.map(|(option, _)| vec![option])
    }

    fn keep_permanents(&self, view: &PlayerView, options: &[ObjectId], max: u8) -> Vec<ObjectId> {
        let card_value = Self::card_value(view);
        let mut ranked = options.to_vec();
        ranked.sort_by_key(|id| {
            let value = view
                .battlefield
                .iter()
                .find(|o| o.id == *id)
                .map_or_else(|| card_value(id), |o| self.given_up(view, o));
            (std::cmp::Reverse(value), *id)
        });
        ranked.truncate(usize::from(max));
        ranked
    }

    /// Orders a public graveyard choice for the player who benefits from it.
    fn sort_graveyard_choices(
        &self,
        view: &PlayerView,
        ranked: &mut [ObjectId],
        value: &impl Fn(&ObjectId) -> i64,
    ) {
        ranked.sort_by_key(|id| {
            let worth = value(id);
            let for_opponent = view
                .object(*id)
                .is_some_and(|object| self.hostile(object.owner, view.seat));
            (if for_opponent { worth } else { -worth }, *id)
        });
    }

    /// The pile to take into the hand (Fact or Fiction); the others go to
    /// the graveyard. By the cards' worth where this profile reads cards,
    /// and by count where it does not or the worth is even: a card in hand
    /// is worth more than the same card in a graveyard, so the bigger pile
    /// is the answer with nothing else to go on. Ties keep the first pile.
    ///
    /// A card in a pile that lies face down counts as [`UNSEEN_CARD`]: how
    /// many there are is all this seat is told.
    pub(crate) fn pile(&self, view: &PlayerView, piles: &[Vec<ObjectId>]) -> usize {
        let value = Self::pile_card_value(view);
        let reads = self.profile.card_skill() >= 2;
        let on_board = piles
            .iter()
            .flatten()
            .any(|id| view.battlefield.iter().any(|b| b.id == *id));
        let minimize = view
            .stack
            .last()
            .is_some_and(|top| self.hostile(top.controller, view.seat));
        let worth = |pile: &Vec<ObjectId>| -> (i64, usize) {
            let sum: i64 = if reads {
                if on_board {
                    pile.iter()
                        .map(|id| {
                            view.battlefield
                                .iter()
                                .find(|b| b.id == *id)
                                .map_or(0, |o| Self::permanent_worth(view, o).max(0))
                        })
                        .sum()
                } else {
                    pile.iter().map(|id| value(id).max(0)).sum()
                }
            } else {
                0
            };
            (sum, pile.len())
        };
        let mut best = 0;
        for (i, pile) in piles.iter().enumerate().skip(1) {
            let better = if minimize {
                worth(pile) < worth(&piles[best])
            } else {
                worth(pile) > worth(&piles[best])
            };
            if better {
                best = i;
            }
        }
        best
    }

    /// The looked-at cards a scry sends to the bottom or a surveil into the
    /// graveyard, worst first; `None` below the skill that reads cards at
    /// all.
    ///
    /// Only a card worth less than nothing goes: unknown cards are kept,
    /// because an id alone is not information about the top of a library.
    pub(crate) fn send_away(&self, view: &PlayerView, cards: &[ObjectId]) -> Option<Vec<ObjectId>> {
        if self.profile.card_skill() < 2 {
            return None;
        }
        let value = Self::card_value(view);
        let mut away: Vec<ObjectId> = cards.iter().copied().filter(|id| value(id) < 0).collect();
        away.sort_by_key(|id| (value(id), *id));
        Some(away)
    }

    /// [`Self::card_value`] of a card in a pile, face up or face down.
    pub(crate) fn pile_card_value(view: &PlayerView) -> impl Fn(&ObjectId) -> i64 + '_ {
        let value = Self::card_value(view);
        move |id| {
            if id.is_face_down_in_pile() {
                UNSEEN_CARD
            } else {
                value(id)
            }
        }
    }

    /// What a card is worth to this seat right now: a land by how many it
    /// already has, a spell by how far its mana value is out of reach. Zero
    /// for a card whose identity this seat cannot see.
    pub(crate) fn card_value(view: &PlayerView) -> impl Fn(&ObjectId) -> i64 + '_ {
        Self::card_value_to(view, view.seat)
    }

    /// As [`Self::card_value`], to `player`, whose lands decide what a card
    /// is worth in their hand.
    fn card_value_to(
        view: &PlayerView,
        player: baylee_core::ids::PlayerId,
    ) -> impl Fn(&ObjectId) -> i64 + '_ {
        let lands = view
            .battlefield_of(player)
            .filter(|o| o.types.contains(TypeSet::LAND))
            .count();
        move |id: &ObjectId| -> i64 {
            let Some(card) = identity(view, *id) else {
                return 0;
            };
            let Some(f) = face(card) else {
                return 0;
            };
            if f.types.contains(TypeSet::LAND) {
                if lands < 4 {
                    2000
                } else if lands >= 7 {
                    -100
                } else {
                    200
                }
            } else {
                800 - i64::from(
                    f.mana_cost
                        .cmc()
                        .saturating_sub(u32::try_from(lands).unwrap_or(u32::MAX)),
                ) * 150
            }
        }
    }

    /// The colour to name for mana being made. Restricted mana (CR 106.6) is
    /// named for the spells it may pay for and no others: Ancient Ziggurat's
    /// named white for the Swords to Plowshares beside the Birds it was
    /// tapped for would pay for neither.
    pub(crate) fn color(
        &self,
        view: &PlayerView,
        options: &[ManaColor],
        context: &DecisionContext<'_>,
    ) -> ManaColor {
        if let Some(color) = self.resolution_color(view, options, context.effects) {
            return color;
        }
        let only_for = crate::restricted::only_for(context.effects);
        if only_for.is_none()
            && let Some(color) = owed_color(view, options)
        {
            return color;
        }
        let may_pay = |id: ObjectId| {
            only_for.is_none_or(|restriction| self.admits(view, &restriction, context.source, id))
        };
        if self.profile.card_skill() >= 2
            && let Some(color) = self.planned_color(view, options, &may_pay)
        {
            return color;
        }
        options
            .iter()
            .copied()
            .max_by_key(|&color| {
                let demand: u32 = own_casts(view)
                    .filter(|&id| may_pay(id))
                    .filter_map(|id| Some(spell_cost(view, id, face(identity(view, id)?)?)))
                    .map(|cost| {
                        cost.symbols()
                            .filter(|s| s.colors().intersects(color_set(color)))
                            .count() as u32
                    })
                    .sum();
                let floating = view.seat(resource_player(view)).map_or(0, |s| {
                    baylee_client_core::manapool::plain(&s.mana_pool, color)
                });
                (
                    i64::from(demand) * 100 - i64::from(floating) * 150,
                    std::cmp::Reverse(color.index()),
                )
            })
            .unwrap_or(ManaColor::Colorless)
    }

    /// Tactical color selection for resolution-scoped `Effect::ChooseColor` /
    /// `ProtectionFromChosenColor`: prefers the opponent's strongest board color
    /// for protection, prevention, sweeps, or hand disruption.
    fn resolution_color(
        &self,
        view: &PlayerView,
        options: &[ManaColor],
        effects: &[Effect],
    ) -> Option<ManaColor> {
        let is_res_color = effects.iter().any(|e| {
            matches!(
                e,
                Effect::ChooseColor
                    | Effect::GrantProtectionFromChosenColorUntilEot { .. }
                    | Effect::ProtectionFromChosenColor { .. }
            )
        });
        if !is_res_color || options.is_empty() {
            return None;
        }
        let symmetric_sweep = effects.iter().any(|e| {
            matches!(
                e,
                Effect::DestroyAll { .. }
                    | Effect::DestroyLandsWithoutCreatureRegeneration
                    | Effect::PutAllInLibrary { .. }
                    | Effect::ReturnAllToHand {
                        opponents_only: false,
                        ..
                    }
            )
        });
        let positive_count = effects.iter().any(|e| {
            matches!(
                e,
                Effect::CreateTokenN { .. } | Effect::GainLife { .. } | Effect::GainLifeFor { .. }
            )
        });
        let me = view.seat;
        options
            .iter()
            .copied()
            .filter(|&c| c != ManaColor::Colorless)
            .max_by_key(|&mc| {
                let set = color_set(mc);
                let mut score = 0_i64;
                for o in &view.battlefield {
                    if !o.colors.intersects(set) {
                        continue;
                    }
                    let weight = 100 + i64::from(o.power.unwrap_or(0).max(0)) * 40;
                    if positive_count || self.hostile(o.controller, me) {
                        score += weight;
                    } else if symmetric_sweep {
                        score -= weight;
                    }
                }
                (score, std::cmp::Reverse(mc.index()))
            })
    }

    /// Reconstruct a useful payment from this view instead of remembering a
    /// previous decision. The mana choice has no legal-action offer attached;
    /// projected untapped sources are estimates here, never actions to send.
    fn planned_color(
        &self,
        view: &PlayerView,
        options: &[ManaColor],
        may_pay: &impl Fn(ObjectId) -> bool,
    ) -> Option<ManaColor> {
        let sources = remaining_sources(view);
        let seat = view.seat(resource_player(view))?;
        let mut best = None;
        for &color in options {
            // The prompt does not carry an amount. One unit is a conservative
            // estimate; variable or multi-mana production may do better.
            let Some(pool) = one_more(seat.mana_pool, color) else {
                continue;
            };
            for id in own_casts(view) {
                if !may_pay(id) {
                    continue;
                }
                let Some(card) = identity(view, id) else {
                    continue;
                };
                let Some(f) = face(card) else { continue };
                if f.types.contains(TypeSet::LAND) {
                    continue;
                }
                let score = self.spell_score(view, card) + self.noise(view, id);
                if score <= 0 {
                    continue;
                }
                let cost = spell_cost(view, id, f);
                let Some(plan) = manaplan::plan_frozen(&cost, &pool, &sources) else {
                    continue;
                };
                let quality = (
                    score,
                    std::cmp::Reverse(plan.taps()),
                    std::cmp::Reverse(color.index()),
                );
                if best.as_ref().is_none_or(|(old, _)| quality > *old) {
                    best = Some((quality, color));
                }
            }
        }
        best.map(|(_, color)| color)
    }

    /// What may pay for `spell` when a restricted tap can (CR 106.6): the
    /// unrestricted sources, with the best restricted tap whose filter admits
    /// it in place of whatever else that permanent makes; and that tap.
    ///
    /// One restricted tap and not every one: after the first, the next plan
    /// cannot see its mana floating (`restricted`).
    fn paying_for(
        &self,
        view: &PlayerView,
        restricted: &[Offer],
        plain: &[Source],
        spell: ObjectId,
    ) -> Option<(Vec<Source>, Source)> {
        let best = restricted
            .iter()
            .filter(|o| {
                o.only_for.as_ref().is_some_and(|restriction| {
                    self.admits(view, restriction, Some(o.source.id), spell)
                })
            })
            .min_by_key(|o| {
                (
                    o.source.priced,
                    o.source.preserve,
                    std::cmp::Reverse(o.source.amount),
                    std::cmp::Reverse(o.source.colors.len()),
                    o.source.id,
                )
            })?;
        let mut sources: Vec<Source> = plain
            .iter()
            .filter(|s| s.id != best.source.id)
            .cloned()
            .collect();
        // Last, because `manaplan::plan` sends its steps in source order and
        // restricted mana has to be the last tap: once it floats, no plan
        // counts it, and the engine's own merge makes the spell castable only
        // when the rest is already there.
        sources.push(best.source.clone());
        Some((sources, best.source.clone()))
    }

    /// Every candidate is paid for before a tap is committed. A five-mana
    /// card beside two lands used to make the agent tap both, then pass.
    pub(crate) fn spell_or_mana(
        &self,
        view: &PlayerView,
        legal: &LegalActions,
    ) -> Option<PlayerAction> {
        let reserve = self.reserve(view, own_main_phase(view));
        self.spend_on(view, legal, reserve, |view, id, card, _| {
            if self.times_instants() && !self.instant_moment(view, legal, id, card) {
                return None;
            }
            Some(self.spell_score(view, card) + self.noise(view, id))
        })
    }

    /// The next tap toward a price this seat owes in a payment window
    /// ([`pay_owed`]), planned as this level's generation plans it: from
    /// [`crate::AIProfile::FULL_CASTS`] through the shared planner
    /// ([`pay_owed_full`]).
    pub(crate) fn owed_tap(&self, view: &PlayerView, legal: &LegalActions) -> Option<PlayerAction> {
        if self.profile.plays(crate::AIProfile::FULL_CASTS) {
            pay_owed_full(
                view,
                legal,
                self.profile.plays(crate::AIProfile::RUN_EQUIPMENT_MANA),
            )
        } else {
            pay_owed(view, legal)
        }
    }

    /// Whether the planner pays for `card` from what the seat has, holding
    /// nothing back: the card is one the offer lets it cast and pay for
    /// while it is cast (`legal.payable`), it prints no X (an X is announced
    /// from the mana the planner means to make, which a cast paid afterwards
    /// has not made), and [`Self::spend_on`] finds the taps for it. What a
    /// search tries as a spell at a root ([`crate::AIProfile::SPELL_ROOTS`]),
    /// whatever this level's own scoring makes of it.
    pub(crate) fn pays_for(&self, view: &PlayerView, legal: &LegalActions, card: ObjectId) -> bool {
        legal.payable.contains(&card)
            && identity(view, card)
                .and_then(face)
                .is_some_and(|f| !f.mana_cost.has_variable())
            && self
                .spend_on(view, legal, 0, |_, id, _, _| (id == card).then_some(1))
                .is_some()
    }

    /// Whether this level's own reading calls casting `card` now a waste,
    /// whatever its score: every target it could name is on the wrong side
    /// of the table, a removal has nothing to take, a sweep or a mode gains
    /// nothing ([`Self::bad_removal_exchange`]), or it is an instant whose
    /// moment this is not ([`Self::instant_moment`]). What a search does not
    /// try as a spell at a root from [`crate::AIProfile::SOUND_ROOTS`].
    pub(crate) fn wasted_cast(
        &self,
        view: &PlayerView,
        legal: &LegalActions,
        card: ObjectId,
    ) -> bool {
        let Some(printed) = identity(view, card) else {
            return false;
        };
        let Some(f) = face(printed) else {
            return false;
        };
        let spells = baylee_cards::by_index(printed.index).map_or(&[][..], |def| {
            def.abilities_for_face(usize::from(printed.face))
        });
        self.bad_removal_exchange(view, printed, f, spells)
            || !self.instant_moment(view, legal, card, printed)
    }

    /// Whether the face `card` that object `id` shows, which prints no
    /// flash, is offered now where a sorcery could not be cast: an effect
    /// lets it be cast as though it had flash (Sigarda's Aid's Equipment,
    /// CR 601.3b; a type a Leyline names). The engine asked that timing,
    /// grants included, so its offer of the ordinary way is the reading
    /// (`timing::offered_ordinary`), and nothing here reads a grant off a
    /// card. Inside a sorcery window the offer cannot tell, and the card is
    /// cast there as a sorcery-speed one is. From
    /// [`crate::AIProfile::GRANTED_FLASH`].
    pub(crate) fn flash_granted_now(
        &self,
        view: &PlayerView,
        legal: &LegalActions,
        id: ObjectId,
        card: CardIdentity,
    ) -> bool {
        self.profile.plays(crate::AIProfile::GRANTED_FLASH)
            && !baylee_client_core::timing::sorcery_window(view)
            && identity(view, id) == Some(card)
            && baylee_client_core::timing::offered_ordinary(view, legal, id)
    }

    /// Whether `card`, the face object `id` is cast as, is cast at instant
    /// speed now: printed ([`has_instant_speed`]) or granted
    /// ([`Self::flash_granted_now`]).
    fn instant_speed_now(
        &self,
        view: &PlayerView,
        legal: &LegalActions,
        id: ObjectId,
        card: CardIdentity,
        f: &FaceDef,
    ) -> bool {
        has_instant_speed(card, f) || self.flash_granted_now(view, legal, id, card)
    }

    /// Whether now is `card`'s moment ([`crate::timing`]): always for a
    /// card the engine offers at sorcery speed alone, and for an
    /// instant-speed one, printed or granted, when what it is for can
    /// happen now. `card` is the face object `id` is cast as.
    fn instant_moment(
        &self,
        view: &PlayerView,
        legal: &LegalActions,
        id: ObjectId,
        card: CardIdentity,
    ) -> bool {
        let Some(f) = face(card) else {
            return true;
        };
        if !self.instant_speed_now(view, legal, id, card, f) {
            return true;
        }
        let spells = baylee_cards::by_index(card.index).map_or(&[][..], |def| {
            def.abilities_for_face(usize::from(card.face))
        });
        // Cast now, it is sacrificed this turn: it waits for its main phase.
        if baylee_cards_dsl::sacrificed_after_flash(spells) {
            return false;
        }
        // A modal spell that can counter is held as a counter is; its other
        // modes read as lasting. A spell that prints its own moment (a
        // casting condition, Camouflage's piles) keeps it: `spell_score`
        // asks `optional::not_now` of it.
        let own_moment = spells.iter().any(|ability| match ability {
            AbilityDef::ModalSpell { modes, .. } | AbilityDef::Modal { modes, .. } => {
                modes.iter().any(|m| m.effects.iter().any(counter))
            }
            AbilityDef::Spell {
                condition, effects, ..
            } => {
                condition.is_some()
                    || effects
                        .iter()
                        .any(|e| matches!(e, Effect::BlockInPilesAtRandomThisTurn))
            }
            _ => false,
        });
        own_moment || self.its_moment(view, crate::timing::cast_effects(spells).unwrap_or(&[]), 0)
    }

    /// The spell worth casting most by `score`, or the next mana ability
    /// toward it: [`Self::spell_or_mana`] with the scoring handed in.
    ///
    /// `score` is asked of each spell the view could cast, with the mana
    /// `available` to pay for it (an X comes out of that), and a spell it
    /// scores at nothing or below — or does not score — stays where it is.
    /// The rest is the one planner for both scorings: what is affordable,
    /// what floats first, which source taps next, and the `reserve` a main
    /// phase keeps up for an instant.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn spend_on(
        &self,
        view: &PlayerView,
        legal: &LegalActions,
        reserve: u32,
        score: impl Fn(&PlayerView, ObjectId, CardIdentity, u64) -> Option<i64>,
    ) -> Option<PlayerAction> {
        if self.profile.plays(crate::AIProfile::FULL_CASTS) {
            return self.spend_on_full(view, legal, reserve, score);
        }
        let seat = view.seat(resource_player(view))?;
        let pool = &seat.mana_pool;
        let (restricted, plain) = split_restricted(offers(view, legal));
        let plain = usable(view, legal, plain);
        let main = own_main_phase(view);
        let available = pool.total() + plain.iter().map(|s| u64::from(s.amount)).sum::<u64>();
        let mut best: Option<(i64, PlayerAction)> = None;
        for id in own_casts(view).chain(legal.castable.iter().copied()) {
            let Some(card) = identity(view, id) else {
                continue;
            };
            let Some(f) = face(card) else {
                continue;
            };
            if f.types.contains(TypeSet::LAND) {
                continue;
            }
            let instant = has_instant_speed(card, f);
            if !legal.castable.contains(&id) && (!main && !instant || !f.castable_from_hand) {
                continue;
            }
            // Nothing is tapped for a card the engine would not cast once it
            // is paid for: a spell with no legal target, say (CR 601.2c).
            if !legal.castable_once_paid(id) {
                continue;
            }
            if view.sorcery_lock.is_some() && !main {
                continue;
            }
            let Some(score) = score(view, id, card, available).filter(|score| *score > 0) else {
                continue;
            };
            // What the reserve leaves to spend on this spell.
            let budget = if main && !instant {
                available.saturating_sub(u64::from(reserve))
            } else {
                available
            };
            let printed = spell_price(
                view,
                id,
                Some(card),
                legal,
                baylee_engine::choice::CastModeKind::Normal,
                spell_cost(view, id, f),
            );
            let (cost, floats_first) = aim(
                view,
                legal,
                card,
                f,
                printed,
                &plain,
                u32::try_from(budget).unwrap_or(u32::MAX),
            );
            let Some(cost) = self.exact_x_cost(view, id, card, &printed, cost) else {
                continue;
            };
            if stillborn(f, &printed, &cost)
                || self.unreachable_x_graveyard_target(view, id, card, &printed, &cost)
            {
                continue;
            }
            // A price floated before the cast is checked against the pool the
            // planner reads, which holds no restricted mana (`restricted`).
            let paying = if floats_first || restricted.is_empty() {
                None
            } else {
                self.paying_for(view, &restricted, &plain, id)
            };
            let (sources, last_tap) = paying
                .as_ref()
                .map_or((&plain[..], None), |(all, only)| (&all[..], Some(only)));
            // An offer may include optional life-to-mana resources. Refuse a
            // plan that only works by paying our last life, before announcing it.
            if !crate::granted::viable_cast(view, legal, &cost, sources) {
                continue;
            }
            let spell_harm = self.spell_total_harm(view, Some(id), card, f);
            let action = if legal.castable.contains(&id)
                && (!floats_first || manaplan::plan_frozen(&cost, pool, &[]).is_some())
            {
                PlayerAction::CastSpell { card: id }
            } else {
                let Some(plan) = manaplan::plan_frozen(&cost, pool, sources) else {
                    continue;
                };
                if !plan_survives(view, &plan.steps, spell_harm) {
                    continue;
                }
                let Some(step) = plan.steps.first() else {
                    continue;
                };
                match step.tap {
                    Tap::Intrinsic => PlayerAction::ActivateManaAbility {
                        source: step.source,
                    },
                    Tap::Ability(ability_index) => PlayerAction::ActivateAbility {
                        source: step.source,
                        ability_index,
                    },
                }
            };
            // Establish a board before reserving answers. Once a creature is
            // out, holding the last two mana can protect the investment.
            // Restricted mana pays for this spell first and could hold up
            // nothing else.
            let spent = cost
                .cmc()
                .saturating_sub(last_tap.map_or(0, |r| u32::from(r.amount)));
            if main && !instant && available.saturating_sub(u64::from(spent)) < u64::from(reserve) {
                continue;
            }
            if best.as_ref().is_none_or(|(value, _)| score > *value) {
                best = Some((score, action));
            }
        }
        best.map(|(_, action)| action)
    }

    pub(crate) fn reserve(&self, view: &PlayerView, main: bool) -> u32 {
        if !main || self.profile.hold_up == HoldUp::None {
            return 0;
        }
        if self.times_instants() {
            return self.timed_reserve(view);
        }
        if !view
            .battlefield_of(view.seat)
            .any(|o| o.types.contains(TypeSet::CREATURE))
        {
            return 0;
        }
        if self.strategy.scouted_opponents
            && !self.strategy.known_threat
            && !view.seats.iter().any(|s| {
                self.hostile(s.player, view.seat) && crate::board_pressure(view, s.player) > 2
            })
        {
            return 0;
        }
        if self.profile.hold_up == HoldUp::ThreatAware
            && !view.seats.iter().any(|s| {
                self.hostile(s.player, view.seat)
                    && (s.hand_count > 0 || crate::board_pressure(view, s.player) > 2)
            })
        {
            return 0;
        }
        let held = cheapest_answer(&view.hand);
        if held > 0
            && self.profile.plays(crate::AIProfile::TEAM_PLAY)
            && self.an_ally_holds_the_answer(view, cheapest_answer)
        {
            return 0;
        }
        held
    }

    /// What a level that times its instants keeps up in its own main phase
    /// ([`crate::timing`]). Before combat, a combat trick's mana while a
    /// creature of its own can attack: what it would develop goes down
    /// after combat, where the trick has had its chance. And once it has a
    /// creature, a counterspell's mana while an opponent holds a card to
    /// cast. Never mana for an instant that could as well be cast now, nor
    /// for one whose moment is the opponents' end step.
    fn timed_reserve(&self, view: &PlayerView) -> u32 {
        let mut creatures = view
            .battlefield_of(view.seat)
            .filter(|o| o.types.contains(TypeSet::CREATURE));
        let mut can_attack = false;
        let mut any = false;
        for o in &mut creatures {
            any = true;
            can_attack |= crate::combat::ready(o) && !o.summoning_sick;
        }
        let trick = if view.phase == baylee_view::Phase::FirstMain && can_attack {
            cheapest_trick(&view.hand)
        } else {
            0
        };
        let threat = view
            .seats
            .iter()
            .any(|s| self.hostile(s.player, view.seat) && s.hand_count > 0);
        let quiet = self.strategy.scouted_opponents && !self.strategy.known_threat;
        let mut counter = if any && threat && !quiet {
            cheapest_counter(&view.hand)
        } else {
            0
        };
        if counter > 0 && self.an_ally_holds_the_answer(view, cheapest_counter) {
            counter = 0;
        }
        trick.max(counter)
    }

    /// Whether a teammate this seat is shown the hand of holds a cheap
    /// answer (`held` measures a hand: [`cheapest_answer`], or
    /// [`cheapest_counter`] from [`crate::AIProfile::INSTANT_TIMING`]) and
    /// the untapped lands to cast it, and is the one of the two who keeps it
    /// up: the lower seat. Then this seat develops instead of holding mana
    /// up beside it, and the side still has its answer. The lower seat keeps
    /// its own up, so two allies who see each other's hands never both tap
    /// out on the strength of the other.
    fn an_ally_holds_the_answer(
        &self,
        view: &PlayerView,
        held: fn(&[baylee_view::HandObject]) -> u32,
    ) -> bool {
        view.shared_hands.iter().any(|hand| {
            let ally = hand.player;
            if ally >= view.seat || self.hostile(ally, view.seat) {
                return false;
            }
            let held = held(&hand.cards);
            let open = view
                .battlefield_of(ally)
                .filter(|o| o.types.contains(TypeSet::LAND))
                .filter(|o| !o.status.contains(baylee_view::ObjectStatus::TAPPED))
                .count();
            held > 0 && usize::try_from(held).is_ok_and(|held| open >= held)
        })
    }

    /// Whether a sweep sized by X gains nothing at any X this level reads
    /// ([`crate::AIProfile::SIZED_SWEEPS`]): it is cast where some X gains
    /// something. A rider beside the sweep (a token, a card) is worth
    /// something this does not price, so such a sweep is held back only
    /// where it loses.
    fn sized_sweep_loses(
        &self,
        view: &PlayerView,
        id: Option<ObjectId>,
        effects: &[Effect],
    ) -> bool {
        self.profile.plays(crate::AIProfile::SIZED_SWEEPS)
            && self
                .best_sweep_x(view, id, effects, 1, SWEEP_X_READ)
                .is_some_and(|(net, _)| net < i64::from(effects.iter().all(board_sweeper)))
    }

    fn bad_removal_exchange(
        &self,
        view: &PlayerView,
        card: CardIdentity,
        f: &FaceDef,
        spells: &[AbilityDef],
    ) -> bool {
        if spells.iter().any(|a| {
            matches!(a, AbilityDef::Spell { effects, .. }
            if effects.iter().any(removal))
        }) && !view
            .battlefield
            .iter()
            .any(|o| self.hostile(o.controller, view.seat) && !o.types.contains(TypeSet::LAND))
        {
            return true;
        }
        let id = own_casts(view).find(|&id| identity(view, id) == Some(card));
        // From generation 11, no spell whose every target is on the wrong
        // side (`sides`).
        if self.aims_only_wrong(view, id, card, spells) {
            return true;
        }
        // Decide whether the spell has a useful legal-shaped target before
        // spending mana. Merely seeing an enemy permanent is insufficient
        // for colour/type restrictions or a symmetric same-name sweep.
        if let Some(id) = id {
            for ability in spells {
                let AbilityDef::Spell {
                    effects, targets, ..
                } = ability
                else {
                    continue;
                };
                if (effects.iter().any(removal)
                    || (!f.mana_cost.has_variable()
                        && (effects.iter().any(harmful_targeted)
                            || effects.iter().any(|e| {
                                matches!(
                                    e,
                                    Effect::DrawCardsFor {
                                        who: baylee_cards_dsl::PlayerRel::Chosen,
                                        ..
                                    }
                                )
                            }))))
                    && self
                        .aimed_worth(
                            view,
                            crate::worth::Origin::of(view, id),
                            effects,
                            targets.as_ref(),
                            0,
                        )
                        .is_some_and(|(worth, _)| worth <= 0)
                {
                    return true;
                }
            }
        }
        for ability in spells {
            match ability {
                AbilityDef::Spell { effects, .. } => {
                    if !f.mana_cost.has_variable()
                        && self
                            .sweeper_net_worth(view, id, effects)
                            .is_some_and(|net| net <= 0)
                    {
                        return true;
                    }
                    if f.mana_cost.has_variable() && self.sized_sweep_loses(view, id, effects) {
                        return true;
                    }
                }
                AbilityDef::ModalSpell { modes, .. } | AbilityDef::Modal { modes, .. }
                    if !modes
                        .iter()
                        .any(|mode| self.modal_mode_useful(view, id, mode)) =>
                {
                    return true;
                }
                _ => {}
            }
        }
        if f.mandatory_additional_costs
            .contains(&baylee_cards_dsl::CostPart::PayLifeX)
            && spells.iter().any(|a| {
                matches!(a, AbilityDef::Spell { effects, .. }
                if effects.iter().any(|e| matches!(e, Effect::PumpFilter {
                    toughness: baylee_cards_dsl::Amount::NegX, ..
                })))
            })
        {
            let life = view
                .seat(resource_player(view))
                .map_or(0, |s| s.life.saturating_sub(1));
            let useful = view
                .battlefield
                .iter()
                .filter_map(|o| o.toughness)
                .filter(|&t| t > 0 && i32::from(t) <= life)
                .any(|t| self.life_sweep_value(view, u32::try_from(t).unwrap_or(0)) > 0);
            if !useful {
                return true;
            }
        }
        false
    }

    /// Net board worth gained by a pure symmetric sweeper effect list, or `None`
    /// when `effects` is not composed solely of board sweepers.
    fn sweeper_net_worth(
        &self,
        view: &PlayerView,
        id: Option<ObjectId>,
        effects: &[Effect],
    ) -> Option<i64> {
        self.sweeper_net_worth_at(view, id, effects, 0, false)
    }

    /// The X from `min` to `max` at which a sweep printing `effects` gains
    /// this side the most, with what it gains there, the smallest such X:
    /// Savage Twister at the X that takes the opponents' creatures and
    /// leaves this seat's larger one. `None` where `effects` is no sweep.
    pub(crate) fn best_sweep_x(
        &self,
        view: &PlayerView,
        id: Option<ObjectId>,
        effects: &[Effect],
        min: u32,
        max: u32,
    ) -> Option<(i64, u32)> {
        let mut best = None;
        for x in min..=max.max(min) {
            let net = self.sweeper_net_worth_at(view, id, effects, x, true)?;
            if best.is_none_or(|(kept, _)| net > kept) {
                best = Some((net, x));
            }
        }
        best
    }

    /// [`Self::sweeper_net_worth`] with its damage and a mana-value bound
    /// read at `x`; with `riders`, of a list that sweeps and also does
    /// something else (Vampires' Vengeance and its Blood token), which is
    /// left unpriced.
    fn sweeper_net_worth_at(
        &self,
        view: &PlayerView,
        id: Option<ObjectId>,
        effects: &[Effect],
        x: u32,
        riders: bool,
    ) -> Option<i64> {
        let sweeps = if riders {
            effects.iter().any(board_sweeper)
        } else {
            !effects.is_empty() && effects.iter().all(board_sweeper)
        };
        if !sweeps {
            return None;
        }
        let mut net = 0_i64;
        for effect in effects.iter().filter(|effect| board_sweeper(effect)) {
            let keep = match effect {
                Effect::KeepOneOfEachAndSacrificeRest { filters } => Some((*filters, &Filter::Any)),
                Effect::KeepOneOfEachAndSacrificeRestMatching { filters, rest } => {
                    Some((*filters, *rest))
                }
                _ => None,
            };
            if let Some((filters, rest)) = keep {
                net += self.keep_one_of_each_net_worth(view, id, filters, rest)?;
                continue;
            }
            let (filter, opponents_only, check_indest, dmg) = match effect {
                Effect::DestroyAll { filter, .. } => (*filter, false, true, None),
                Effect::DestroyLandsWithoutCreatureRegeneration => {
                    (&Filter::LAND, false, true, None)
                }
                Effect::ExileAll { filter, .. } | Effect::PutAllInLibrary { filter, .. } => {
                    (*filter, false, false, None)
                }
                Effect::ReturnAllToHand {
                    filter,
                    opponents_only,
                } => (*filter, *opponents_only, false, None),
                Effect::DealDamageEach { filter, amount } => (
                    *filter,
                    false,
                    true,
                    Some(crate::tactics::amount(*amount, x)),
                ),
                _ => return None,
            };
            if dmg.is_some_and(|d| d <= 0) {
                continue;
            }
            for o in &view.battlefield {
                if self.swept(filter, view, o, id, x) == Some(false) {
                    continue;
                }
                if check_indest
                    && o.keywords & baylee_cards_dsl::KeywordSet::INDESTRUCTIBLE.bits() != 0
                {
                    continue;
                }
                if let Some(d) = dmg
                    && o.toughness
                        .is_none_or(|t| i32::from(t) - i32::from(o.damage) > d)
                {
                    continue;
                }
                let worth = Self::permanent_worth(view, o);
                // An ally's board is its side's where its level plays as a
                // team: a Wrath that takes a teammate's creatures with the
                // opponents' is no free trade.
                let ours = o.controller == view.seat
                    || (self.profile.plays(crate::AIProfile::TEAM_PLAY)
                        && !self.hostile(o.controller, view.seat));
                if self.hostile(o.controller, view.seat) {
                    net += worth;
                } else if !opponents_only && ours {
                    net -= worth;
                }
            }
        }
        Some(net)
    }

    /// Whether a sweep over `filter` at `x` takes `object`: the filter's
    /// reading, with a bound of "mana value X or less" (Gaze of Granite)
    /// read at `x` where one was announced, which the filter alone cannot
    /// say.
    fn swept(
        &self,
        filter: &Filter,
        view: &PlayerView,
        object: &baylee_view::PublicObject,
        id: Option<ObjectId>,
        x: u32,
    ) -> Option<bool> {
        match filter {
            Filter::CmcAtMostX if x > 0 => Some(object.mana_value <= x),
            Filter::And(parts) if x > 0 => {
                let mut unknown = false;
                for part in *parts {
                    match self.swept(part, view, object, id, x) {
                        Some(false) => return Some(false),
                        None => unknown = true,
                        Some(true) => {}
                    }
                }
                if unknown { None } else { Some(true) }
            }
            _ => self.filter_matches(
                filter,
                view,
                object,
                baylee_cards_dsl::ZoneRef::Battlefield,
                id,
            ),
        }
    }

    /// The best result of choosing one permanent per filter before sacrificing
    /// the rest. The objective is the worth of the whole retained set, not the
    /// sum of independent category winners: a strong multi-type permanent may
    /// have to leave a later category to a weaker card so that both survive.
    fn keep_one_of_each_net_worth(
        &self,
        view: &PlayerView,
        id: Option<ObjectId>,
        filters: &[&Filter],
        rest: &Filter,
    ) -> Option<i64> {
        let mut net = 0;
        for player in view.seats.iter().map(|seat| seat.player) {
            let controlled: Vec<_> = view
                .battlefield_of(player)
                .filter(|object| {
                    self.filter_matches(
                        rest,
                        view,
                        object,
                        baylee_cards_dsl::ZoneRef::Battlefield,
                        id,
                    ) != Some(false)
                })
                .collect();
            let (kept, _) = self.best_keep_one_of_each(view, id, filters, &controlled, None)?;
            for object in controlled {
                if kept.binary_search(&object.id).is_ok() {
                    continue;
                }
                let worth = Self::permanent_worth(view, object);
                if self.hostile(player, view.seat) {
                    net += worth;
                } else if player == view.seat {
                    net -= worth;
                }
            }
        }
        Some(net)
    }

    /// Exact retained-set optimization for the small category lists this
    /// effect prints. Candidates with the same match signature are
    /// interchangeable, so only their most valuable representative survives.
    /// The state cap declines a pathological custom filter list rather than
    /// making spell evaluation exponential without a bound.
    fn best_keep_one_of_each(
        &self,
        view: &PlayerView,
        id: Option<ObjectId>,
        filters: &[&Filter],
        controlled: &[&baylee_view::PublicObject],
        forced: Option<(usize, ObjectId)>,
    ) -> Option<(Vec<ObjectId>, i64)> {
        #[derive(Clone, Copy)]
        struct Candidate {
            id: ObjectId,
            worth: i64,
            matches: u64,
        }

        if filters.len() > u64::BITS as usize {
            return None;
        }
        let mut candidates: Vec<Candidate> = Vec::new();
        for object in controlled {
            let mut matches = 0_u64;
            for (index, filter) in filters.iter().enumerate() {
                if self.filter_matches(
                    filter,
                    view,
                    object,
                    baylee_cards_dsl::ZoneRef::Battlefield,
                    id,
                ) != Some(false)
                {
                    matches |= 1_u64 << index;
                }
            }
            if matches == 0 {
                continue;
            }
            let candidate = Candidate {
                id: object.id,
                worth: Self::permanent_worth(view, object),
                matches,
            };
            let forced_id = forced.map(|(_, id)| id);
            if forced_id == Some(candidate.id) {
                // A dominated candidate still matters when it is the menu
                // answer being evaluated; without it a forced choice could
                // silently turn into a different permanent.
                candidates.push(candidate);
            } else if let Some(existing) = candidates
                .iter_mut()
                .find(|existing| existing.matches == matches && Some(existing.id) != forced_id)
            {
                if (candidate.worth, std::cmp::Reverse(candidate.id))
                    > (existing.worth, std::cmp::Reverse(existing.id))
                {
                    *existing = candidate;
                }
            } else {
                candidates.push(candidate);
            }
        }
        candidates.sort_by_key(|candidate| candidate.id);

        let mut states = std::collections::BTreeMap::new();
        states.insert(Vec::new(), 0_i64);
        for (index, _) in filters.iter().enumerate() {
            let mut next = std::collections::BTreeMap::new();
            for (kept, worth) in &states {
                for candidate in &candidates {
                    if candidate.matches & (1_u64 << index) == 0
                        || forced.is_some_and(|(at, id)| at == index && id != candidate.id)
                    {
                        continue;
                    }
                    let mut selected = kept.clone();
                    let added = if let Err(at) = selected.binary_search(&candidate.id) {
                        selected.insert(at, candidate.id);
                        candidate.worth
                    } else {
                        0
                    };
                    next.entry(selected).or_insert(worth + added);
                    if next.len() > 50_000 {
                        return None;
                    }
                }
            }
            if next.is_empty() {
                // No permanent matching this category means there is no
                // choice to make, not that the whole effect has no answer.
                if candidates
                    .iter()
                    .any(|candidate| candidate.matches & (1_u64 << index) != 0)
                {
                    return None;
                }
            } else {
                states = next;
            }
        }
        let mut best = None;
        for (kept, worth) in states {
            if best
                .as_ref()
                .is_none_or(|(_, best_worth): &(Vec<ObjectId>, i64)| worth > *best_worth)
            {
                best = Some((kept, worth));
            }
        }
        best
    }

    /// Whether a mode of a modal spell has a legal, non-suicidal, non-idle
    /// use on the current board.
    fn modal_mode_useful(
        &self,
        view: &PlayerView,
        id: Option<ObjectId>,
        mode: &baylee_cards_dsl::SpellMode,
    ) -> bool {
        let draws = crate::optional::self_draws(view, mode.effects, 0);
        if draws > 0
            && view
                .seat(resource_player(view))
                .is_some_and(|s| s.library_count <= draws)
        {
            return false;
        }
        let harm = effects_self_harm(mode.effects, true);
        if harm > 0
            && view
                .seat(resource_player(view))
                .is_some_and(|s| harm >= s.life)
        {
            return false;
        }
        let origin_id = id.unwrap_or(ObjectId::new(0x00FF_FFFE, 0));
        let origin = crate::worth::Origin::of(view, origin_id);
        for req in [mode.targets, mode.second_targets].into_iter().flatten() {
            if req.min >= 1
                && self
                    .target_candidates(view, origin, &req)
                    .is_some_and(|n| n < usize::from(req.min))
            {
                return false;
            }
        }
        if id.is_some_and(|id| self.mode_aims_only_wrong(view, id, mode)) {
            return false;
        }
        if mode.targets.is_some_and(|req| req.min >= 1)
            && mode.second_targets.is_none()
            && (mode.effects.iter().any(removal)
                || mode.effects.iter().any(harmful_targeted)
                || mode.effects.iter().any(|e| {
                    matches!(
                        e,
                        Effect::DrawCardsFor {
                            who: baylee_cards_dsl::PlayerRel::Chosen,
                            ..
                        }
                    )
                }))
            && self
                .aimed_worth(view, origin, mode.effects, mode.targets.as_ref(), 0)
                .is_some_and(|(worth, _)| worth <= 0)
        {
            return false;
        }
        if self
            .sweeper_net_worth(view, id, mode.effects)
            .is_some_and(|net| net <= 0)
        {
            return false;
        }
        if self.effects_reach(view, mode.effects, origin_id) == Some(false) {
            return false;
        }
        for effect in mode.effects {
            if counter(effect) && !self.has_counter_target(view, effect) {
                return false;
            }
            if redirect(effect) && !view.stack.iter().any(|o| self.redirect_worth(view, o) > 0) {
                return false;
            }
        }
        true
    }

    /// Whether exiling every spell `filter` names is worth a card: one of an
    /// opponent's goes, countered or not, and none of this side's with it.
    fn exiles_their_spells(&self, view: &PlayerView, filter: &Filter) -> bool {
        let (theirs, ours): (Vec<_>, Vec<_>) = view
            .stack
            .iter()
            .filter(|o| !matches!(o.stack_item, Some(baylee_view::StackItem::Ability { .. })))
            .filter(|o| {
                self.filter_matches(filter, view, o, baylee_cards_dsl::ZoneRef::Stack, None)
                    != Some(false)
            })
            .partition(|o| self.hostile(o.controller, view.seat));
        ours.is_empty()
            && theirs
                .iter()
                .any(|o| !crate::tactics::only_replaces_itself(o))
    }

    fn has_counter_target(&self, view: &PlayerView, effect: &Effect) -> bool {
        if let Effect::ExileAllSpells(filter) = effect {
            return self.exiles_their_spells(view, filter);
        }
        view.stack.iter().any(|o| {
            self.hostile(o.controller, view.seat)
                && crate::tactics::counterable(o)
                && !crate::tactics::only_replaces_itself(o)
                && match effect {
                    Effect::CounterTargetSpell
                    | Effect::CounterTargetSpellToExile
                    | Effect::GainControlOfSpell { .. } => {
                        !matches!(o.stack_item, Some(baylee_view::StackItem::Ability { .. }))
                    }
                    Effect::CounterTargetAbility => {
                        matches!(o.stack_item, Some(baylee_view::StackItem::Ability { .. }))
                    }
                    _ => true,
                }
        })
    }

    /// Total self-harm from casting and resolving `card` (pre-resolution costs
    /// and `SpellCast` triggers plus non-negative resolution self-harm).
    fn spell_total_harm(
        &self,
        view: &PlayerView,
        id: Option<ObjectId>,
        card: CardIdentity,
        f: &FaceDef,
    ) -> i32 {
        let Some(def) = baylee_cards::by_index(card.index) else {
            return 0;
        };
        let spells = def.abilities_for_face(usize::from(card.face));
        let (pre, res) = self.spell_self_harm(view, id, card, f, spells);
        pre.saturating_add(res.max(0))
    }

    /// `(pre_resolution_harm, resolution_harm)` for casting `card`.
    ///
    /// `pre_resolution_harm` includes mandatory additional life costs and
    /// mandatory `SpellCast` / `SpellCastOrCopied` triggers on the battlefield,
    /// which resolve before the spell itself.
    fn spell_self_harm(
        &self,
        view: &PlayerView,
        id: Option<ObjectId>,
        card: CardIdentity,
        f: &FaceDef,
        spells: &[AbilityDef],
    ) -> (i32, i32) {
        let mut pre = cost_self_harm(view, f.mandatory_additional_costs);
        let obj = card_as_object(view, id, card, f);
        for perm in &view.battlefield {
            let perm_is_you = perm.controller == resource_player(view);
            for ability in crate::activate::printed_list(perm) {
                let AbilityDef::Triggered {
                    trigger:
                        baylee_cards_dsl::Trigger::SpellCast(filter)
                        | baylee_cards_dsl::Trigger::SpellCastOrCopied(filter),
                    effects,
                    ..
                } = ability
                else {
                    continue;
                };
                if self.filter_matches(
                    filter,
                    view,
                    &obj,
                    baylee_cards_dsl::ZoneRef::Stack,
                    Some(perm.id),
                ) == Some(true)
                {
                    pre = pre.saturating_add(effects_self_harm(effects, perm_is_you).max(0));
                }
            }
        }
        let mut res = 0_i32;
        let permanent_spell = !f.types.intersects(TypeSet::INSTANT.union(TypeSet::SORCERY));
        for ability in spells {
            match ability {
                AbilityDef::Spell { effects, .. } => {
                    res = res.saturating_add(effects_self_harm(effects, true));
                }
                AbilityDef::Triggered {
                    trigger:
                        baylee_cards_dsl::Trigger::EntersBattlefield(baylee_cards_dsl::Filter::This),
                    effects,
                    ..
                } if permanent_spell => {
                    res = res.saturating_add(effects_self_harm(effects, true));
                }
                _ => {}
            }
        }
        (pre, res)
    }

    /// Mandatory cards `view.seat` will draw from casting and resolving `card`,
    /// including `SpellCast` and `EntersBattlefield` triggers on the board.
    fn spell_mandatory_draws(
        &self,
        view: &PlayerView,
        id: Option<ObjectId>,
        card: CardIdentity,
        f: &FaceDef,
        spells: &[AbilityDef],
    ) -> u32 {
        let mut draws = 0_u32;
        let permanent_spell = !f.types.intersects(TypeSet::INSTANT.union(TypeSet::SORCERY));
        for ability in spells {
            match ability {
                AbilityDef::Spell { effects, .. } if !f.mana_cost.has_variable() => {
                    draws = draws.saturating_add(crate::optional::self_draws(view, effects, 0));
                }
                AbilityDef::Triggered {
                    trigger:
                        baylee_cards_dsl::Trigger::EntersBattlefield(baylee_cards_dsl::Filter::This),
                    effects,
                    ..
                } if permanent_spell => {
                    draws = draws.saturating_add(crate::optional::self_draws(view, effects, 0));
                }
                _ => {}
            }
        }
        let obj = card_as_object(view, id, card, f);
        for perm in &view.battlefield {
            if perm.controller != resource_player(view) {
                continue;
            }
            for ability in crate::activate::printed_list(perm) {
                let AbilityDef::Triggered {
                    trigger, effects, ..
                } = ability
                else {
                    continue;
                };
                let fires = match trigger {
                    baylee_cards_dsl::Trigger::SpellCast(filter)
                    | baylee_cards_dsl::Trigger::SpellCastOrCopied(filter) => {
                        self.filter_matches(
                            filter,
                            view,
                            &obj,
                            baylee_cards_dsl::ZoneRef::Stack,
                            Some(perm.id),
                        ) == Some(true)
                    }
                    baylee_cards_dsl::Trigger::EntersBattlefield(filter) if permanent_spell => {
                        self.filter_matches(
                            filter,
                            view,
                            &obj,
                            baylee_cards_dsl::ZoneRef::Battlefield,
                            Some(perm.id),
                        ) == Some(true)
                    }
                    _ => false,
                };
                if fires {
                    draws = draws.saturating_add(crate::optional::self_draws(view, effects, 0));
                }
            }
        }
        draws
    }

    pub(crate) fn spell_score(&self, view: &PlayerView, card: CardIdentity) -> i64 {
        let Some(f) = face(card) else {
            return 0;
        };
        let Some(def) = baylee_cards::by_index(card.index) else {
            return 0;
        };
        let spells = def.abilities_for_face(usize::from(card.face));
        if crate::optional::not_now(view, spells, |seat| self.hostile(seat, view.seat)) {
            return -10_000;
        }
        let id = own_casts(view).find(|&id| identity(view, id) == Some(card));
        let (pre_harm, res_harm) = self.spell_self_harm(view, id, card, f, spells);
        if view.seat(resource_player(view)).is_some_and(|s| {
            pre_harm >= s.life || pre_harm.saturating_add(res_harm.max(0)) >= s.life
        }) {
            return -10_000;
        }
        let draws = self.spell_mandatory_draws(view, id, card, f, spells);
        if draws > 0
            && view
                .seat(resource_player(view))
                .is_some_and(|s| s.library_count <= draws)
        {
            return -10_000;
        }
        if self.bad_removal_exchange(view, card, f, spells) {
            return -10_000;
        }
        let effects = spells.iter().filter_map(|a| match a {
            AbilityDef::Spell { effects, .. } => Some(*effects),
            _ => None,
        });
        let mut value = 200 + i64::from(f.mana_cost.cmc()) * 100;
        if f.types.contains(TypeSet::CREATURE) {
            value += 250 + i64::from(f.power.unwrap_or(0)) * 60 + self.strategy.creature_bonus;
            if self.strategy.sweeper_risk
                && view
                    .battlefield_of(view.seat)
                    .filter(|o| o.types.contains(TypeSet::CREATURE))
                    .count()
                    >= 2
            {
                value -= 900;
            }
        }
        // What a pact's price takes from the next turn: the mana it asks for,
        // at a turn's worth of development per mana.
        let mut owed_later = 0;
        for effect in effects.flatten() {
            // A deferred price is paid in the next upkeep, from lands that
            // are untapped again by then, and not paying it loses the game.
            // So it is a free spell exactly when every source this seat has
            // makes the price, and even then it is next turn's mana spent.
            if let Some(cost) = deferred_price(spells, effect) {
                if !pays_next_turn(view, cost) {
                    return -10_000;
                }
                owed_later += i64::from(cost.cmc()) * 150;
            }
            // A spell that can't be countered is still a target (#243), and
            // a counter pointed at it resolves and counters nothing. Only a
            // stack object the counter would actually take off counts, and
            // only one worth a card: a cantrip is not (#226).
            if counter(effect) && !self.has_counter_target(view, effect) {
                return -10_000;
            }
            // A redirect is worth what it saves, and this seat's own spell is
            // nothing it needs saving from: Misdirection was cast on the
            // agent's own Path to Exile (#226). The question is the one the
            // redirect's own target asks, so the two cannot disagree.
            if redirect(effect) && !view.stack.iter().any(|o| self.redirect_worth(view, o) > 0) {
                return -10_000;
            }
            if counter(effect) {
                value += 1500 + self.strategy.interaction_bonus;
            }
            if removal(effect) {
                value += 400 + self.strategy.interaction_bonus;
            }
            if matches!(
                effect,
                Effect::DrawCards { .. }
                    | Effect::DrawThenDiscardDrawn { .. }
                    | Effect::DrawCardsFor { .. }
                    | Effect::LookAtTopPick { .. }
                    | Effect::LookAtTopPickThenReorder { .. }
                    | Effect::RevealTopAndSort { .. }
            ) {
                value += 300 + self.strategy.draw_bonus;
            }
        }
        value += self.modal_spell_bonus(view, id, spells);
        if f.types.contains(TypeSet::ARTIFACT) {
            value += self.strategy.artifact_bonus;
        }
        if owed_later > 0 {
            // Worth that turn only against something worth more than it: the
            // best opponent's spell this could answer, as the counter's own
            // target question weighs it.
            let answered = view
                .stack
                .iter()
                .filter(|o| {
                    self.hostile(o.controller, view.seat)
                        && crate::tactics::counterable(o)
                        && !crate::tactics::only_replaces_itself(o)
                })
                .map(|o| crate::tactics::material(o) + self.aimed_at_this_seat(view, o))
                .max()
                .unwrap_or(0);
            if answered < owed_later {
                return -10_000;
            }
            value -= owed_later;
        }
        value
    }

    fn modal_spell_bonus(
        &self,
        view: &PlayerView,
        id: Option<ObjectId>,
        spells: &[AbilityDef],
    ) -> i64 {
        let mut bonus = 0;
        for ability in spells {
            let (AbilityDef::ModalSpell { modes, .. } | AbilityDef::Modal { modes, .. }) = ability
            else {
                continue;
            };
            let useful: Vec<_> = modes
                .iter()
                .filter(|m| self.modal_mode_useful(view, id, m))
                .collect();
            if useful.iter().any(|m| m.effects.iter().any(counter)) {
                bonus += 1500 + self.strategy.interaction_bonus;
            }
            if useful.iter().any(|m| m.effects.iter().any(removal)) {
                bonus += 400 + self.strategy.interaction_bonus;
            }
            if useful.iter().any(|m| {
                m.effects.iter().any(|effect| {
                    matches!(
                        effect,
                        Effect::DrawCards { .. }
                            | Effect::DrawCardsFor { .. }
                            | Effect::LookAtTopPick { .. }
                            | Effect::LookAtTopPickThenReorder { .. }
                            | Effect::RevealTopAndSort { .. }
                    )
                })
            }) {
                bonus += 300 + self.strategy.draw_bonus;
            }
        }
        bonus
    }
}

fn color_set(color: ManaColor) -> baylee_core::color::ColorSet {
    use baylee_core::color::{Color, ColorSet};
    match color {
        ManaColor::White => ColorSet::of(Color::White),
        ManaColor::Blue => ColorSet::of(Color::Blue),
        ManaColor::Black => ColorSet::of(Color::Black),
        ManaColor::Red => ColorSet::of(Color::Red),
        ManaColor::Green => ColorSet::of(Color::Green),
        ManaColor::Colorless => ColorSet::EMPTY,
    }
}

fn counter(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::CounterTargetSpell
            | Effect::CounterTargetSpellToExile
            | Effect::CounterTargetAbility
            | Effect::CounterTargetSpellOrAbility
            | Effect::ExileAllSpells(_)
            | Effect::GainControlOfSpell { .. }
    )
}
fn redirect(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::ChangeTarget { .. }
            | Effect::ChooseNewTargets
            | Effect::ChangeOneTarget { .. }
            | Effect::ChooseNewTargetsOfEvent
    )
}
/// An effect that takes a permanent off the battlefield for good.
pub(crate) fn removal(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Destroy { .. }
            | Effect::DestroyOthersNamedLike { .. }
            | Effect::Exile { .. }
            | Effect::ExileTargetsWithCounters { .. }
            | Effect::ExileTargetsWithSource
            | Effect::PutTargetOnBottomOfLibrary
            // "… or the chosen creature": the target is among what goes.
            | Effect::ChooseCard {
                zone: baylee_cards_dsl::ChooseZone::HandOrTargets(_),
                movement: baylee_cards_dsl::ChooseMove::Exile,
                ..
            }
    ) || (!matches!(
        effect,
        Effect::WithSecondTarget(..) | Effect::WithThirdTarget(..)
    ) && {
        let (then, otherwise) = effect.branches();
        then.iter().chain(otherwise).any(removal)
    })
}

/// An offensive or disruptive targeted effect that must not be cast when
/// every legal target on the board is a loss to this seat.
fn harmful_targeted(effect: &Effect) -> bool {
    if removal(effect) {
        return true;
    }
    match effect {
        Effect::WithSecondTarget(..) | Effect::WithThirdTarget(..) => false,
        Effect::DealDamage { .. }
        | Effect::DamagePermanentAndController { .. }
        | Effect::DealDamageExcessToController { .. }
        | Effect::DealDamageWithCappedLifeGain { .. }
        | Effect::ReturnToHand { .. }
        | Effect::Airbend { .. }
        | Effect::TapTarget
        | Effect::TapTargetSlot(baylee_cards_dsl::TargetSlot::First) => true,
        Effect::PumpTarget {
            power, toughness, ..
        }
        | Effect::PumpTargetSlot {
            power, toughness, ..
        } => crate::tactics::amount(*power, 0) < 0 || crate::tactics::amount(*toughness, 0) < 0,
        Effect::AddCounter { kind, .. } | Effect::PutCountersDivided { kind, .. } => matches!(
            kind,
            baylee_cards_dsl::CounterKind::Minus { .. }
                | baylee_cards_dsl::CounterKind::Stun
                | baylee_cards_dsl::CounterKind::Finality
        ),
        _ => {
            let (then, otherwise) = effect.branches();
            then.iter().chain(otherwise).any(harmful_targeted)
        }
    }
}

/// The largest X a sweep is read at ([`HeuristicAgent::best_sweep_x`]): past
/// the toughness of nearly every creature.
const SWEEP_X_READ: u32 = 20;

/// What a card nobody has shown this seat counts for in a pile: a spell it
/// can cast (`HeuristicAgent::card_value`).
const UNSEEN_CARD: i64 = 800;

/// Whether `effect` is a symmetric board sweeper.
fn board_sweeper(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::DestroyAll { .. }
            | Effect::ExileAll { .. }
            | Effect::PutAllInLibrary { .. }
            | Effect::ReturnAllToHand { .. }
            | Effect::DealDamageEach { .. }
            | Effect::KeepOneOfEachAndSacrificeRest { .. }
            | Effect::KeepOneOfEachAndSacrificeRestMatching { .. }
    )
}

/// Self-harm (`life` paid or lost / damage taken by `view.seat`) from
/// activating mana ability `ability_index` on `id` (`None` for the intrinsic
/// basic-land tap).
pub(crate) fn mana_ability_harm(
    view: &PlayerView,
    id: ObjectId,
    ability_index: Option<u32>,
) -> i32 {
    let Some(object) = view.object(id) else {
        return 0;
    };
    let tap_harm = tap_trigger_harm(view, object);
    let Some(index) = ability_index else {
        return tap_harm;
    };
    if let Some(slot) = baylee_engine::choice::granted_slot(index)
        && object.granted_mana_for(slot).is_some()
    {
        return tap_harm;
    }
    let Some(
        AbilityDef::Activated { cost, effects, .. }
        | AbilityDef::ActivatedConditional { cost, effects, .. },
    ) = crate::activate::printed(view, id, index)
    else {
        return tap_harm;
    };
    tap_harm
        .saturating_add(cost_self_harm(view, cost.parts))
        .saturating_add(effects_self_harm(effects, true).max(0))
}

/// What one activation of mana ability `ability_index` of `id` costs beyond
/// the tap, as the ability itself says it: the life it pays or loses to its
/// own effects, and the permanents it sacrifices. A trigger the tap sets off
/// ([`tap_trigger_harm`]) is no part of it: that resolves later.
///
/// The Mana-AI's static input reads this (`crate::mana`, #595): [`priced`]
/// says only *that* a tap costs something.
pub(crate) fn mana_ability_price(
    view: &PlayerView,
    id: ObjectId,
    ability_index: Option<u32>,
) -> (i32, i32) {
    let Some(index) = ability_index else {
        return (0, 0);
    };
    if view.object(id).is_some_and(|object| {
        baylee_engine::choice::granted_slot(index)
            .is_some_and(|slot| object.granted_mana_for(slot).is_some())
    }) {
        return (0, 0);
    }
    let Some(
        AbilityDef::Activated { cost, effects, .. }
        | AbilityDef::ActivatedConditional { cost, effects, .. },
    ) = crate::activate::printed(view, id, index)
    else {
        return (0, 0);
    };
    let sacrificed = cost
        .parts
        .iter()
        .filter(|part| {
            matches!(
                part,
                baylee_cards_dsl::CostPart::SacrificeSelf
                    | baylee_cards_dsl::CostPart::Sacrifice(_)
            )
        })
        .count()
        + price_sacrifices(view, id, cost.parts, effects);
    // Signed: a gain (The Great Henge's two life) lowers the price, as the
    // walk's node shows it; a conditional effect counts where its condition
    // holds on the view (Tomb of Urami's damage unless an Ogre is there).
    (
        cost_self_harm(view, cost.parts).saturating_add(price_effects(view, effects)),
        i32::try_from(sacrificed).unwrap_or(i32::MAX),
    )
}

/// The permanents the effects of a mana ability sacrifice: its own, outright or
/// when its last counter of a kind is gone (Gemstone Mine).
fn price_sacrifices(
    view: &PlayerView,
    id: ObjectId,
    parts: &[baylee_cards_dsl::CostPart],
    effects: &[Effect],
) -> usize {
    effects
        .iter()
        .map(|effect| match effect {
            Effect::SacrificeSelf => 1,
            Effect::IfNoCountersOnSelf { kind, then } => {
                let kind = crate::worth::counter_view(*kind);
                let held = view.object(id).map_or(0, |object| {
                    object
                        .counters
                        .iter()
                        .filter(|entry| entry.kind == kind)
                        .map(|entry| usize::from(entry.count))
                        .sum::<usize>()
                });
                let removed: usize = parts
                    .iter()
                    .map(|part| match part {
                        baylee_cards_dsl::CostPart::RemoveCounterSelf { kind: of, n }
                            if crate::worth::counter_view(*of) == kind =>
                        {
                            usize::from(*n)
                        }
                        _ => 0,
                    })
                    .sum();
                if held.saturating_sub(removed) == 0 {
                    price_sacrifices(view, id, parts, then)
                } else {
                    0
                }
            }
            Effect::IfCondition {
                condition,
                then,
                otherwise,
            } => {
                if condition_holds(view, condition).unwrap_or(true) {
                    price_sacrifices(view, id, parts, then)
                } else {
                    price_sacrifices(view, id, parts, otherwise)
                }
            }
            Effect::Sequence(inner) => price_sacrifices(view, id, parts, inner),
            _ => 0,
        })
        .sum()
}

/// [`effects_self_harm`] for [`mana_ability_price`]: the same sums, and the
/// branch of a conditional effect that the view says is taken.
fn price_effects(view: &PlayerView, effects: &[Effect]) -> i32 {
    effects
        .iter()
        .map(|effect| match effect {
            Effect::IfCondition {
                condition,
                then,
                otherwise,
            } => {
                if condition_holds(view, condition).unwrap_or(true) {
                    price_effects(view, then)
                } else {
                    price_effects(view, otherwise)
                }
            }
            Effect::Sequence(inner) => price_effects(view, inner),
            Effect::DealDamage {
                amount,
                target: baylee_cards_dsl::TargetSpec::Player(who),
            }
            | Effect::LoseLife {
                amount,
                target: who,
            } if player_rel_hits_you(*who, true) => price_amount(view, amount),
            Effect::GainLife { amount } => -price_amount(view, amount),
            Effect::GainLifeFor { amount, who } if player_rel_hits_you(*who, true) => {
                -price_amount(view, amount)
            }
            _ => 0,
        })
        .fold(0_i32, i32::saturating_add)
}

/// An amount as a price reads it: a conditional one by the branch the view
/// says is taken.
fn price_amount(view: &PlayerView, amount: &baylee_cards_dsl::Amount) -> i32 {
    match amount {
        baylee_cards_dsl::Amount::IfCondition {
            condition,
            then,
            otherwise,
        } => price_amount(
            view,
            if condition_holds(view, condition).unwrap_or(false) {
                then
            } else {
                otherwise
            },
        ),
        other => crate::tactics::amount(*other, 0).max(0),
    }
}

/// Whether `condition` holds for the deciding player, where the view can say
/// (a count of permanents of one subtype); `None` otherwise.
fn condition_holds(view: &PlayerView, condition: &baylee_cards_dsl::Condition) -> Option<bool> {
    use baylee_cards_dsl::{Condition, Filter};
    let count = |filter: &Filter| -> Option<usize> {
        let Filter::HasSubtype(subtype) = filter else {
            return None;
        };
        let you = resource_player(view);
        Some(
            view.battlefield
                .iter()
                .filter(|object| object.controller == you && object.subtypes.contains(*subtype))
                .count(),
        )
    };
    match condition {
        Condition::ControlCountAtMost(filter, most) => Some(count(filter)? <= usize::from(*most)),
        Condition::ControlCount(filter, least) => Some(count(filter)? >= usize::from(*least)),
        Condition::Not(inner) => condition_holds(view, inner).map(|held| !held),
        // The view does not say who has the city's blessing; ten permanents
        // (Ascend) are what it takes.
        Condition::CitysBlessing => {
            let you = resource_player(view);
            Some(
                view.battlefield
                    .iter()
                    .filter(|object| object.controller == you)
                    .count()
                    >= 10,
            )
        }
        _ => None,
    }
}

fn cost_self_harm(view: &PlayerView, parts: &[baylee_cards_dsl::CostPart]) -> i32 {
    parts
        .iter()
        .map(|part| match part {
            baylee_cards_dsl::CostPart::PayLife(n) => i32::from(*n),
            baylee_cards_dsl::CostPart::PayCommanderColors => view
                .seat(resource_player(view))
                .and_then(|s| s.commanders.first())
                .and_then(|c| view.object(c.object))
                .map_or(1, |o| {
                    i32::try_from(o.colors.iter().count()).unwrap_or(1).max(1)
                }),
            _ => 0,
        })
        .fold(0_i32, i32::saturating_add)
}

fn player_rel_hits_you(rel: baylee_cards_dsl::PlayerRel, controller_is_you: bool) -> bool {
    use baylee_cards_dsl::PlayerRel;
    if controller_is_you {
        matches!(
            rel,
            PlayerRel::You
                | PlayerRel::EachPlayer
                | PlayerRel::ControllerOfEvent
                | PlayerRel::EventPlayer
                | PlayerRel::OwnerOfSource
        )
    } else {
        matches!(
            rel,
            PlayerRel::Opponent
                | PlayerRel::EachOpponent
                | PlayerRel::EachPlayer
                | PlayerRel::ControllerOfEvent
                | PlayerRel::EventPlayer
        )
    }
}

/// Net self-harm to `view.seat` from unconditional damage/life-loss/life-gain
/// effects in `effects`, evaluated with `controller_is_you`.
fn effects_self_harm(effects: &[Effect], controller_is_you: bool) -> i32 {
    effects
        .iter()
        .map(|effect| match effect {
            Effect::DealDamage {
                amount,
                target: baylee_cards_dsl::TargetSpec::Player(who),
            }
            | Effect::LoseLife {
                amount,
                target: who,
            } if player_rel_hits_you(*who, controller_is_you) => {
                crate::tactics::amount(*amount, 0).max(0)
            }
            Effect::GainLife { amount } if controller_is_you => {
                -crate::tactics::amount(*amount, 0).max(0)
            }
            Effect::GainLifeFor { amount, who } if player_rel_hits_you(*who, controller_is_you) => {
                -crate::tactics::amount(*amount, 0).max(0)
            }
            Effect::Sequence(inner) => effects_self_harm(inner, controller_is_you),
            _ => 0,
        })
        .fold(0_i32, i32::saturating_add)
}

fn plan_survives(view: &PlayerView, steps: &[manaplan::Step], spell_harm: i32) -> bool {
    let Some(seat) = view.seat(resource_player(view)) else {
        return true;
    };
    let tap_harm = steps
        .iter()
        .map(|step| {
            let index = match step.tap {
                Tap::Intrinsic => None,
                Tap::Ability(i) => Some(i),
            };
            mana_ability_harm(view, step.source, index)
        })
        .fold(0_i32, i32::saturating_add);
    let total = tap_harm.saturating_add(spell_harm.max(0));
    total == 0 || total < seat.life
}

fn card_as_object(
    view: &PlayerView,
    id: Option<ObjectId>,
    card: CardIdentity,
    f: &FaceDef,
) -> baylee_view::PublicObject {
    let mut subtypes = baylee_core::types::SubtypeSet::EMPTY;
    for &subtype in f.subtypes {
        subtypes.insert(subtype);
    }
    let colors = f.mana_cost.colors().union(f.color_indicator);
    let seat = resource_player(view);
    baylee_view::PublicObject {
        battle_protector: None,
        id: id.unwrap_or(ObjectId::new(0x00FF_FFFE, 0)),
        card: Some(card),
        rules: None,
        prepared_spell: None,
        name: f.name.into(),
        controller: seat,
        owner: seat,
        commander: false,
        status: baylee_view::ObjectStatus::default(),
        types: f.types,
        supertypes: f.supertypes,
        subtypes,
        chosen_subtype: None,
        second_chosen_subtype: None,
        chosen_card_type: None,
        chosen_number: None,
        chosen_name: None,
        chosen_opponent: None,
        chosen_color: None,
        chosen_x: None,
        linked_exile: Vec::new(),
        unlocked_doors: None,
        suspended: false,
        plotted: false,
        warped: false,
        suspected: false,
        marks: baylee_view::PermanentMarks::NONE,
        class_level: None,
        token: None,
        colors,
        mana_value: f.mana_cost.cmc(),
        keywords: baylee_cards::by_index(card.index).map_or(0, |def| {
            def.keywords_for_face(usize::from(card.face)).bits()
        }),
        power: f.power,
        toughness: f.toughness,
        base_power: f.power,
        base_toughness: f.toughness,
        loyalty: f.loyalty,
        damage: 0,
        counters: Vec::new(),
        attached_to: None,
        targets: Vec::new(),
        stack_item: None,
        times_kicked: 0,
        bought_back: false,
        summoning_sick: false,
        does_not_untap: false,
        ability_mana_spending: baylee_core::mana::ManaSpending::EXACT,
        granted_mana: None,
        board_mana: None,
        flashback: None,
        grants: Vec::new(),
        ability_sources: Vec::new(),
        word_changes: Vec::new(),
    }
}

/// One tap toward what this seat owes inside a payment window (CR 605.3a).
///
/// The window is an ordinary priority round, which is exactly what made it
/// invisible. A seat that has just agreed to pay ward's tax is handed
/// priority over untapped lands with **nothing castable** — the tax is not a
/// spell, so [`Policy::spell_or_mana`] finds no candidate to pay for and
/// every path below it passes. The agent said yes and then lost the spell
/// anyway, which is worse than having said no. `PlayerView::owed` is the
/// engine saying the price out loud, and this is its only reader.
///
/// **Nothing is tapped toward a price the seat cannot finish.**
/// [`manaplan::plan`] answers `None` when no assignment of the offered
/// sources covers the whole cost, and `None` here means pass: a seat that
/// taps two of the three lands it needs has lost the mana *and* the spell,
/// where a seat that taps none has lost only what it had already agreed to
/// lose. The refusal is therefore before the first tap and not after it.
///
/// It terminates on its own. `owed` is the total that was asked rather than
/// the remainder, and `plan` spends the floating pool first — so each tap
/// leaves one fewer step, and a pool that covers the price plans no steps at
/// all, which is the pass that closes the window.
pub(crate) fn pay_owed(view: &PlayerView, legal: &LegalActions) -> Option<PlayerAction> {
    let owed = match view.owed? {
        ManaPayment::Fixed(cost) => cost,
        ManaPayment::AnyAmount { preventable_damage } => {
            ManaCost::from_symbol_generic(preventable_damage)
        }
        ManaPayment::Variable { min, .. } => ManaCost::from_symbol_generic(min),
    };
    // `owed` is what the *awaited* seat owes, and that is only this seat
    // while this seat is the one being asked. Both fields ride in every
    // view, so reading one without the other would have a seat paying for
    // somebody else's window.
    if view.awaiting != Some(view.seat) {
        return None;
    }
    let seat = view.seat(resource_player(view))?;
    let sources = sources(view, legal);
    let normal = manaplan::plan_frozen(&owed, &seat.mana_pool, &sources);
    if normal.is_none() && matches!(view.owed, Some(ManaPayment::Fixed(_))) {
        return crate::granted::pay_fixed(view, legal, &owed, &sources);
    }
    let plan = normal.or_else(|| {
        // Partial prevention still helps when the full amount is unreachable.
        if matches!(view.owed, Some(ManaPayment::AnyAmount { .. })) {
            let one_more = seat.mana_pool.total() - seat.mana_pool.restricted_total() + 1;
            manaplan::plan_frozen(
                &ManaCost::from_symbol_generic(u32::try_from(one_more).ok()?),
                &seat.mana_pool,
                &sources,
            )
        } else {
            None
        }
    })?;
    if !plan_survives(view, &plan.steps, 0) {
        return None;
    }
    let step = plan.steps.first()?;
    Some(match step.tap {
        Tap::Intrinsic => PlayerAction::ActivateManaAbility {
            source: step.source,
        },
        Tap::Ability(ability_index) => PlayerAction::ActivateAbility {
            source: step.source,
            ability_index,
        },
    })
}

/// The colour that keeps a price this seat owes payable, inside its payment
/// window.
///
/// [`pay_owed`] taps toward the price, but a land that makes one of two
/// colours asks again which, and that question used to be answered for the
/// spells in hand. With a pact's `{3}{U}{U}` owed and a Hallowed Fountain
/// tapped, white was named for nothing in hand, the two Islands left could
/// no longer make both blue, the plan came back `None` and the seat passed
/// into the loss it had agreed to pay against. Every profile answers this
/// one: naming a colour the price cannot use is not a judgement a weaker
/// seat is allowed to get wrong once it said yes.
///
/// Each option is tried in the pool; of those that still leave a plan over
/// the untapped sources, the price's own colours come first. `None` when
/// nothing is owed, or when the price does not care (every option keeps it
/// reachable, as for ward's generic tax, or none does): the hand decides
/// those as before.
fn owed_color(view: &PlayerView, options: &[ManaColor]) -> Option<ManaColor> {
    let ManaPayment::Fixed(owed) = view.owed.filter(|_| view.awaiting == Some(view.seat))? else {
        return None;
    };
    let seat = view.seat(resource_player(view))?;
    let sources = remaining_sources(view);
    let keeps: Vec<ManaColor> = options
        .iter()
        .copied()
        .filter(|&color| {
            one_more(seat.mana_pool, color)
                .is_some_and(|pool| manaplan::plan_frozen(&owed, &pool, &sources).is_some())
        })
        .collect();
    if keeps.len() == options.len() {
        return None;
    }
    keeps.into_iter().max_by_key(|&color| {
        let named = owed
            .symbols()
            .filter(|s| s.colors().intersects(color_set(color)))
            .count();
        (named, std::cmp::Reverse(color.index()))
    })
}

/// `pool` with one more mana of `color` floating in it.
fn one_more(
    mut pool: baylee_view::ManaPoolView,
    color: ManaColor,
) -> Option<baylee_view::ManaPoolView> {
    let amount = match color {
        ManaColor::White => &mut pool.white,
        ManaColor::Blue => &mut pool.blue,
        ManaColor::Black => &mut pool.black,
        ManaColor::Red => &mut pool.red,
        ManaColor::Green => &mut pool.green,
        ManaColor::Colorless => &mut pool.colorless,
    };
    *amount = amount.checked_add(1)?;
    Some(pool)
}

/// Whether an ability charges anything beyond tapping the permanent.
///
/// `mana_shape` has already refused a **mana** price (`cost.mana` must be
/// `ZERO`), so what is left is `cost.parts` — the half it never looks at, and
/// the half that sells the land. `{T}` is the only part a mana source may
/// carry for free, so this is a `matches!` on that one variant rather than a
/// list of the expensive ones: a `CostPart` added tomorrow is priced by
/// default, which is the direction that cannot go quiet. `{Q}` is not on the
/// free side either — untapping a permanent is a different button from
/// tapping it, whatever mana comes out.
pub(crate) fn priced(cost: &baylee_cards_dsl::Cost) -> bool {
    cost.parts
        .iter()
        .any(|part| !matches!(part, baylee_cards_dsl::CostPart::TapSelf))
}

/// Read only offered, simple mana taps. One permanent is one source even
/// when its intrinsic and printed abilities both appear in the offer.
///
/// **What a tap costs is part of the ranking**, and it was not. The dedup
/// below is the only thing in either planner enforcing "one permanent taps
/// once" — nothing under `manaplan::plan` keys on `ObjectId` — so the entry
/// that survives it is the only mode the agent will ever use for that
/// permanent, and the key decided that on mana made and colours reached.
/// Havenwood Battleground prints `{T}: Add {G}` beside `{T}, Sacrifice this
/// land: Add {G}{G}`, so `Reverse(amount)` kept the sacrifice and threw the
/// free tap away: the agent sold the land for a mana it already had. Spire of
/// Industry is the same shape one column later — equal amounts, five colours
/// against one — and paid the life whenever colourless was what the plan
/// asked for.
///
/// So `priced` sorts **before** the amount. Free first, and among free modes
/// the old order is untouched. A permanent whose *only* mana ability is
/// priced is unaffected: the dedup keeps one entry per permanent whatever the
/// key says, so this changes which mode survives and never how many.
///
/// Restricted taps are left out: what their mana may pay for is a question
/// about one spell, which [`HeuristicAgent::paying_for`] asks.
pub(crate) fn sources(view: &PlayerView, legal: &LegalActions) -> Vec<Source> {
    usable(view, legal, split_restricted(offers(view, legal)).1)
}

/// [`sources`], ranked by the colours `claims` want as well as the hand's:
/// the mana costs of what else the seat may spend mana on
/// ([`crate::board_claims`]), so a land that alone pays one of them is kept
/// as a scarce colour of the hand is (`manaplan::prioritize`). The house
/// ranks by its hand alone, as it always has; the planners every other
/// caller reads (the seat, the client, the trained AI's menu) pass the board.
pub(crate) fn sources_keeping(
    view: &PlayerView,
    legal: &LegalActions,
    claims: &[ManaCost],
) -> Vec<Source> {
    let mut sources = usable(
        view,
        legal,
        split_restricted(offers_claimed(view, legal, claims, false)).1,
    );
    feed(view, &mut sources);
    sources
}

/// [`sources_keeping`] for a human or LLM seat menu, keeping painlands offered
/// even at 1 life (CR 601.2g, 605.3b, 704.3) behind every painless tap.
pub(crate) fn seat_sources_keeping(
    view: &PlayerView,
    legal: &LegalActions,
    claims: &[ManaCost],
) -> Vec<Source> {
    let mut sources = usable(
        view,
        legal,
        split_restricted(offers_claimed(view, legal, claims, true)).1,
    );
    feed(view, &mut sources);
    sources
}

/// Names, on each source whose mana ability taps another permanent as its
/// cost (Urza, Lord High Artificer's "Tap an untapped artifact you control",
/// Springleaf Drum's "Tap an untapped creature you control"), the untapped
/// permanents that cost may tap, so a plan leaves it one
/// (`manaplan::Fodder`). Without them Urza and the Mox it alone could tap
/// were two mana in a plan where they are one (report 01a23254).
///
/// The seat's readers only (and through `crate::plan_for_spell` the
/// trained AI's menu and the challenge solver): the house reads its
/// sources through [`sources`] and plans as it was frozen
/// (`docs/house-ai.md` §"The frozen reference"). A filter the view cannot
/// read counts as matching, as [`cap_shared_sacrifices`] counts it: the
/// direction that may offer a plan the engine refuses, and never hides one
/// it would take.
fn feed(view: &PlayerView, sources: &mut [Source]) {
    let me = resource_player(view);
    let mut agent: Option<HeuristicAgent> = None;
    for source in sources.iter_mut() {
        let Tap::Ability(index) = source.tap else {
            continue;
        };
        let Some(
            AbilityDef::Activated { cost, .. } | AbilityDef::ActivatedConditional { cost, .. },
        ) = crate::activate::printed(view, source.id, index)
        else {
            continue;
        };
        let Some(filter) = cost.parts.iter().find_map(|part| match part {
            CostPart::TapOther(filter) => Some(*filter),
            _ => None,
        }) else {
            continue;
        };
        let agent = agent.get_or_insert_with(|| HeuristicAgent::new(crate::AIProfile::default()));
        let candidates = view
            .battlefield
            .iter()
            .filter(|o| o.controller == me && o.id != source.id)
            .filter(|o| {
                !o.status.contains(baylee_view::ObjectStatus::TAPPED)
                    && !o.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
            })
            .filter(|o| {
                agent.filter_matches(
                    filter,
                    view,
                    o,
                    baylee_cards_dsl::ZoneRef::Battlefield,
                    Some(source.id),
                ) != Some(false)
            })
            .map(|o| o.id)
            .collect();
        source.fodder = Some(manaplan::Fodder {
            candidates,
            taps_self: cost.parts.contains(&CostPart::TapSelf),
        });
    }
}

/// The restricted taps on offer as the planner reads what they make, one
/// source each, and nothing of what they may pay for: that is the engine's
/// statement (`LegalActions::restricted_taps`), which [`crate::spend`]
/// reads.
pub(crate) fn restricted_sources(view: &PlayerView, legal: &LegalActions) -> Vec<Source> {
    split_restricted(offers(view, legal))
        .0
        .into_iter()
        .map(|offer| offer.source)
        .collect()
}

/// Whether any mana ability on offer is restricted in what its mana may pay
/// for (Vodalian Arcanist's `{C}`): a cheap look at the printed abilities, so
/// that a board without one skips reading every offer again.
pub(crate) fn offers_restricted_mana(view: &PlayerView, legal: &LegalActions) -> bool {
    use baylee_cards_dsl::AbilityDef;
    legal.abilities.iter().any(|&(id, index)| {
        matches!(
            crate::activate::printed(view, id, index),
            Some(
                AbilityDef::Activated { effects, .. }
                    | AbilityDef::ActivatedConditional { effects, .. }
            ) if crate::restricted::only_for(effects).is_some()
        ) && crate::is_mana_ability(view, id, index)
    })
}

/// [`restricted_sources`] for a human or LLM seat menu (`allow_lethal = true`),
/// with what a triggered mana ability adds to each ([`with_bonus`]).
pub(crate) fn seat_restricted_sources(view: &PlayerView, legal: &LegalActions) -> Vec<Source> {
    with_bonus(
        view,
        split_restricted(offers_claimed(view, legal, &[], true))
            .0
            .into_iter()
            .map(|offer| offer.source)
            .collect(),
    )
}

/// `sources` with the mana a triggered mana ability adds whenever each is
/// tapped (CR 605.1b), as [`usable`] adds it to the unrestricted ones:
/// Kinnan, Bonder Prodigy's "add one mana of any type that permanent
/// produced", Wild Growth's `{G}`.
///
/// A restricted tap without it was worth less than its permanent's
/// unrestricted one, and `spend::beside` keeps the permanent's larger mode:
/// under Kinnan, Delighted Halfling's `{C}` was two mana and its legendary
/// mana of any colour one, so the `{C}{C}` stood in for the Halfling and
/// Koma, Cosmos Serpent had one green where the Halfling and Dryad Arbor
/// made two (report 01a23c32). Kinnan's mana is not restricted itself;
/// earmarked beside the Halfling's for the one spell it pays, it is
/// under-counted, which is `manaplan`'s third rule.
///
/// For the seat's readers; the house reads its restricted taps without it,
/// as it was frozen.
pub(crate) fn with_bonus(view: &PlayerView, mut sources: Vec<Source>) -> Vec<Source> {
    for source in &mut sources {
        if let Some(object) = view.object(source.id) {
            apply_triggered_mana_bonus(view, object, source);
        }
    }
    sources
}

/// The restricted taps and the rest. Moved out only when there are any: this
/// runs at every priority, and a board without restricted mana is the usual
/// one.
fn split_restricted(mut offers: Vec<Offer>) -> (Vec<Offer>, Vec<Offer>) {
    if offers.iter().all(|o| o.only_for.is_none()) {
        return (Vec::new(), offers);
    }
    let restricted = offers.extract_if(.., |o| o.only_for.is_some()).collect();
    (restricted, offers)
}

/// One offered mana tap, before the one-permanent-one-source dedup.
struct Offer {
    source: Source,
    /// What its mana may be spent on, when it is restricted (CR 106.6).
    only_for: Option<baylee_cards_dsl::ManaRestriction>,
}

/// Every offered simple mana tap, restricted ones with their filter, ranked
/// by the colours the hand wants: the house's reading.
fn offers(view: &PlayerView, legal: &LegalActions) -> Vec<Offer> {
    offers_claimed(view, legal, &[], false)
}

/// [`offers`], ranked by the colours `claims` want beside the hand's
/// ([`sources_keeping`]).
#[allow(clippy::too_many_lines)]
fn offers_claimed(
    view: &PlayerView,
    legal: &LegalActions,
    claims: &[ManaCost],
    allow_lethal: bool,
) -> Vec<Offer> {
    // The price rides on `manaplan::Source` itself. It used to be paired
    // with the source only until the dedup had run, because the solver asked
    // nothing but what comes out; since #165's second half the solver ranks
    // whole permanents by it too, and reaches for a priced tap only where no
    // clean one fits the pip.
    //
    // **`bundle` on `Source` is not this flag.** `priced` is what the tap
    // *costs*; `bundle` is how `colors` is *read* — one of each, or a choice
    // of one. Folding them compiles and passes every test on either side,
    // because the client's tests build a `Source` directly and never come
    // through here. Three readers currently agree about the same family of
    // lands from three directions — `mana_bundle`, `duplicates_intrinsic`
    // and this field — and one flag doing two jobs would silently make that
    // one reader wearing three names.
    let life = view
        .seat(resource_player(view))
        .map_or(i32::MAX, |s| s.life);
    let mut result: Vec<Offer> = Vec::new();
    let mut harms: Vec<i32> = Vec::new();
    for &id in &legal.mana_abilities {
        if legal.activation_increase(id) > 0 {
            continue;
        }
        let harm = mana_ability_harm(view, id, None);
        if !allow_lethal && harm > 0 && harm >= life {
            continue;
        }
        if let Some(object) = view.object(id)
            && let Some(mut source) = manaplan::intrinsic_source(id, &object.subtypes)
        {
            // CR 305.6: the intrinsic tap of a basic land type costs the tap
            // and nothing else, and a land with two types (a Swamp under
            // Yavimaya) makes either colour.
            if harm > 0 || taps_set_off_a_trigger(view, object) {
                source.priced = true;
            }
            source.snow = object
                .supertypes
                .contains(baylee_core::types::SupertypeSet::SNOW);
            result.push(Offer {
                source,
                only_for: None,
            });
            harms.push(harm);
        }
    }
    for &(id, index) in &legal.abilities {
        if legal.activation_increase(id) > 0 {
            continue;
        }
        let harm = mana_ability_harm(view, id, Some(index));
        if !allow_lethal && harm > 0 && harm >= life {
            continue;
        }
        let Some(object) = view.object(id) else {
            continue;
        };
        let source = if let Some(slot) = baylee_engine::choice::granted_slot(index)
            && object.granted_mana_for(slot).is_some()
        {
            object
                .granted_mana_for(slot)
                // A granted ability is free by construction: `GrantedMana`
                // carries colours and an amount and no cost at all, and the
                // registry lookup below would be reaching for a printed
                // ability that has nothing to do with the grant.
                .map(|m| (m.colors.clone(), m.amount, false, false, None))
        } else {
            printed_mana_offer(view, id, index, object)
        };
        if let Some((colors, amount, bundle, priced, only_for)) = source {
            // A tap that sets off the permanent's own trigger (City of
            // Brass) or a board trigger (Psychic Venom, Manabarbs) puts
            // that trigger on the stack before the spell.
            let priced = priced || harm > 0 || taps_set_off_a_trigger(view, object);
            result.push(Offer {
                source: Source {
                    id,
                    tap: Tap::Ability(index),
                    colors,
                    amount,
                    // Whether the colours are a fixed package, rather than
                    // alternatives, belongs to the ability's own reading.
                    bundle,
                    priced,
                    preserve: 0,
                    snow: object
                        .supertypes
                        .contains(baylee_core::types::SupertypeSet::SNOW),
                    dear: None,
                    converter: None,
                    bonus: Vec::new(),
                    fodder: None,
                },
                only_for,
            });
            harms.push(harm);
        }
    }
    let costs: Vec<_> = view
        .hand
        .iter()
        .filter_map(|o| {
            face(o.card).map(|f| {
                if let Some(color) = f.x_mana_color {
                    f.mana_cost.combine(&ManaCost::from_symbol(
                        baylee_core::mana::ManaSymbol::of_color(color),
                    ))
                } else {
                    f.mana_cost
                }
            })
        })
        .chain(claims.iter().copied())
        .collect();
    let mut ranked: Vec<_> = result.iter().map(|offer| offer.source.clone()).collect();
    // The registry's answer, as the client's: a land used for more than
    // mana (Karakas) is tapped last.
    manaplan::prioritize(&mut ranked, view, &costs, &|face| {
        baylee_cards::by_index(face.card).map_or(baylee_cards_dsl::UseBeyondMana::Nothing, |def| {
            def.use_beyond_mana(usize::from(face.face))
        })
    });
    for ((offer, source), harm) in result.iter_mut().zip(ranked).zip(harms) {
        let pain_penalty = u32::try_from(harm.max(0))
            .unwrap_or(u32::MAX)
            .saturating_mul(20_000);
        let lock_penalty = if view
            .object(offer.source.id)
            .is_some_and(|o| tap_destroys_or_locks(view, o))
        {
            15_000
        } else {
            0
        };
        offer.source.preserve = source
            .preserve
            .saturating_add(pain_penalty)
            .saturating_add(lock_penalty);
    }
    result
}

type ManaOfferParts = (
    Vec<ManaColor>,
    u8,
    bool,
    bool,
    Option<baylee_cards_dsl::ManaRestriction>,
);

fn printed_mana_offer(
    view: &PlayerView,
    id: ObjectId,
    index: u32,
    object: &baylee_view::PublicObject,
) -> Option<ManaOfferParts> {
    let a = crate::activate::printed(view, id, index)?;
    let (AbilityDef::Activated {
        cost,
        effects,
        mana_ability: true,
        timing,
        ..
    }
    | AbilityDef::ActivatedConditional {
        cost,
        effects,
        mana_ability: true,
        timing,
        ..
    }) = a
    else {
        return None;
    };
    // CR 601.2g, 605.3a: "Activate only as an instant" (`PriorityOnly`, e.g.
    // Lion's Eye Diamond, Diamond Lion, Rhystic Cave) cannot be activated in a
    // payment window, and `DiscardHand` discards a spell in hand before it can
    // be cast; standalone Priority activation still works via `!only_makes_mana`.
    if matches!(timing, baylee_cards_dsl::ActivationTiming::PriorityOnly)
        || cost
            .parts
            .contains(&baylee_cards_dsl::CostPart::DiscardHand)
    {
        return None;
    }
    // An ability that is one "if" (Gemstone Caverns, River of Tears): the
    // host ran the condition and says what the tap makes now.
    if let Some(branched) = baylee_cards_dsl::mana_branched(cost, effects) {
        let board = object.board_mana.as_ref().filter(|m| m.index == index)?;
        return Some((
            board.colors.clone(),
            branched.amount,
            false,
            priced(cost),
            None,
        ));
    }
    // "For each color among permanents you control" (Bloom Tender): the host
    // read the board, and the tap makes one of each it names.
    if baylee_cards_dsl::mana_of_each_color(cost, effects).is_some() {
        let board = object.board_mana.as_ref().filter(|m| m.index == index)?;
        let amount = u8::try_from(board.colors.len()).ok()?;
        return Some((board.colors.clone(), amount, true, priced(cost), None));
    }
    let rider = effects.iter().any(|e| !matches!(e, Effect::AddMana { .. }));
    // The planner's door, as the client's: a tap that also does
    // something else (Adarkar Wastes' damage) is still a source,
    // and `priced` keeps it behind every clean one.
    let Some((kind, amount, _)) = baylee_cards_dsl::mana_with_riders(cost, effects) else {
        // A tap that says "add" twice (a bounce land's {U}{R}) is a package:
        // one of each, and no colour to ask.
        let colors = baylee_cards_dsl::mana_bundle(cost, effects)?;
        let amount = u8::try_from(colors.len()).ok()?;
        return Some((colors, amount, true, priced(cost) || rider, None));
    };
    let colors = match kind {
        ManaSource::Fixed(c) => vec![c],
        ManaSource::Choice(c) => c.to_vec(),
        _ => object
            .board_mana
            .as_ref()
            .filter(|m| m.index == index)?
            .colors
            .clone(),
    };
    // A noted activation produces every projected entry, including repeats;
    // it never asks which of those colours to take. Other board counts keep
    // the ordinary reading used by the client, so both planners agree.
    let bundle = kind == ManaSource::NotedActivationMana;
    let amount = if bundle {
        u8::try_from(colors.len()).ok()?
    } else {
        amount
            .or_else(|| crate::mana_poured(view, id, effects))
            .filter(|amount| *amount > 0)?
    };
    Some((
        colors,
        amount,
        bundle,
        priced(cost) || rider,
        crate::restricted::only_for(effects),
    ))
}

/// The paid mana abilities on offer, each read as the trade it is
/// (`baylee_cards_dsl::mana_conversion`): the ones the pool pays now
/// (`legal.abilities`) and the ones waiting on mana that does not float yet
/// (`legal.unpaid_abilities`), which is where a filter land's stands on an
/// empty pool. One the seat's life could not survive the tap of is left out,
/// as [`offers`] leaves out a source.
pub(crate) fn converters(view: &PlayerView, legal: &LegalActions) -> Vec<(ObjectId, Converter)> {
    let life = view
        .seat(resource_player(view))
        .map_or(i32::MAX, |s| s.life);
    legal
        .abilities
        .iter()
        .copied()
        .chain(
            legal
                .unpaid_abilities
                .iter()
                .map(|&(id, index, _)| (id, index)),
        )
        .filter(|&(id, _)| legal.activation_increase(id) == 0)
        .filter_map(|(id, index)| {
            let (AbilityDef::Activated {
                cost,
                effects,
                timing,
                ..
            }
            | AbilityDef::ActivatedConditional {
                cost,
                effects,
                timing,
                ..
            }) = crate::activate::printed(view, id, index)?
            else {
                return None;
            };
            if matches!(timing, baylee_cards_dsl::ActivationTiming::PriorityOnly)
                || cost
                    .parts
                    .contains(&baylee_cards_dsl::CostPart::DiscardHand)
            {
                return None;
            }
            let conversion = baylee_cards_dsl::mana_conversion(cost, effects)?;
            let harm = mana_ability_harm(view, id, Some(index));
            (harm <= 0 || harm < life).then_some((
                id,
                Converter {
                    tap: Tap::Ability(index),
                    cost: conversion.cost,
                    colors: conversion.colors,
                    bundle: conversion.bundle,
                    picks: conversion.picks,
                },
            ))
        })
        .collect()
}

/// Keeps no more sources that sacrifice "a permanent matching F" than there
/// are permanents matching F to sacrifice (CR 118.3, 701.21a).
///
/// Three Diamond Kaleidoscopes each read "Sacrifice a Prism token: Add one
/// mana of any color" as a free-standing source, so one Prism token paid for
/// three mana in a plan, and an offer to tap two of them for `{W}` each was
/// made with a single token on the table. The planner counts a permanent
/// once ([`manaplan::keep_one_per_permanent`]) but a sacrificed resource
/// belongs to no permanent, so the count is made here, where the view can
/// say how many there are. A filter the view cannot read counts as matching,
/// the direction that offers a plan the engine may refuse and never hides one
/// it would accept.
fn cap_shared_sacrifices(view: &PlayerView, sources: &mut Vec<Source>) {
    let agent = HeuristicAgent::new(crate::AIProfile::default());
    let me = resource_player(view);
    let mut taken: Vec<(&'static Filter, usize)> = Vec::new();
    sources.retain(|source| {
        let Tap::Ability(index) = source.tap else {
            return true;
        };
        let Some(
            AbilityDef::Activated { cost, .. } | AbilityDef::ActivatedConditional { cost, .. },
        ) = crate::activate::printed(view, source.id, index)
        else {
            return true;
        };
        let Some(filter) = cost.parts.iter().find_map(|part| match part {
            CostPart::Sacrifice(filter) => Some(*filter),
            _ => None,
        }) else {
            return true;
        };
        let available = view
            .battlefield
            .iter()
            .filter(|o| o.controller == me)
            .filter(|o| {
                agent.filter_matches(
                    filter,
                    view,
                    o,
                    baylee_cards_dsl::ZoneRef::Battlefield,
                    Some(source.id),
                ) != Some(false)
            })
            .count();
        let slot = taken
            .iter()
            .position(|(f, _)| *f == filter)
            .unwrap_or_else(|| {
                taken.push((filter, 0));
                taken.len() - 1
            });
        taken[slot].1 += 1;
        taken[slot].1 <= available
    });
}

/// One source per permanent, the mode [`sources`] explains, with its priced
/// alternative kept beside it (`manaplan::keep_one_per_permanent`) and its
/// paid mana ability ([`converters`]).
fn usable(view: &PlayerView, legal: &LegalActions, offers: Vec<Offer>) -> Vec<Source> {
    let mut result: Vec<Source> = offers.into_iter().map(|o| o.source).collect();
    result.sort_by_key(|s| {
        (
            s.id,
            s.priced,
            s.preserve,
            std::cmp::Reverse(s.amount),
            std::cmp::Reverse(s.colors.len()),
            matches!(s.tap, Tap::Ability(_)),
        )
    });
    let dear_preserve: Vec<(ObjectId, Tap, u32)> = result
        .iter()
        .filter(|s| s.priced)
        .map(|s| (s.id, s.tap, s.preserve))
        .collect();
    manaplan::keep_one_per_permanent(&mut result);
    cap_shared_sacrifices(view, &mut result);
    for s in &mut result {
        if let Some(dear) = &s.dear
            && let Some(&(_, _, p)) = dear_preserve
                .iter()
                .find(|&&(id, tap, _)| id == s.id && tap == dear.tap)
        {
            s.preserve = s.preserve.saturating_add(p / 200);
        }
        if let Some(object) = view.object(s.id) {
            apply_triggered_mana_bonus(view, object, s);
        }
    }
    manaplan::add_converters(&mut result, converters(view, legal));
    result
}

pub(crate) fn plan_for_activation(
    cost: &ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    legal: &LegalActions,
    source: ObjectId,
    taps_self: bool,
) -> Option<manaplan::Plan> {
    let spending = view
        .object(source)
        .map_or(pool.spending, |o| o.ability_mana_spending);
    let mut pool = *pool;
    pool.spending = spending;
    let (restricted, plain) = split_restricted(offers(view, legal));
    let plain = usable(view, legal, plain);
    let others: Vec<Source> = plain.iter().filter(|s| s.id != source).cloned().collect();
    // The source last, whatever else it could pay with: an ability on a
    // permanent mostly wants the permanent as it is, and a land animated by
    // its own tap is a creature that cannot block (codex attempt 32, q173).
    // A cost that taps it leaves it no mana to give at all.
    activation_plan(cost, &pool, view, &others, &restricted, source, true).or_else(|| {
        if taps_self {
            return None;
        }
        activation_plan(cost, &pool, view, &plain, &restricted, source, false)
    })
}

/// The plan from `plain`, or from `plain` and the best restricted tap whose
/// mana may pay for an ability of `source`; `source`'s own restricted tap
/// only when it is not `reserved`.
fn activation_plan(
    cost: &ManaCost,
    pool: &baylee_view::ManaPoolView,
    view: &PlayerView,
    plain: &[Source],
    restricted: &[Offer],
    source: ObjectId,
    reserved: bool,
) -> Option<manaplan::Plan> {
    if let Some(plan) = manaplan::plan_frozen(cost, pool, plain) {
        return Some(plan);
    }
    if restricted.is_empty() {
        return None;
    }
    let agent = HeuristicAgent::new(crate::AIProfile::default());
    let best = restricted
        .iter()
        .filter(|o| !reserved || o.source.id != source)
        .filter(|o| {
            o.only_for.as_ref().is_some_and(|restriction| {
                agent.admits_activation(view, restriction, Some(o.source.id), source)
            })
        })
        .min_by_key(|o| {
            (
                o.source.priced,
                o.source.preserve,
                std::cmp::Reverse(o.source.amount),
                std::cmp::Reverse(o.source.colors.len()),
                o.source.id,
            )
        })?;
    let mut all: Vec<Source> = plain
        .iter()
        .filter(|s| s.id != best.source.id)
        .cloned()
        .collect();
    all.push(best.source.clone());
    manaplan::plan_frozen(cost, pool, &all)
}

/// Whether `id` may be tapped for: the engine lists it as castable once paid
/// ([`LegalActions::castable_once_paid`]), which is where whether it has a
/// legal target for every target it must have is answered (CR 601.2c), and
/// the timing and mandatory costs the view can read agree.
///
/// The targets were read here off the view, and only for graveyard and stack
/// specs: every battlefield and player spec answered yes, so Terror over a
/// board of black creatures, Fear with no creature to enchant and Disenchant
/// with nothing to destroy had their lands tapped and the cast refused
/// (NEW-04, 3.11.2026). The engine's answer counts protection, hexproof and
/// every filter, and is about this seat's own cards only.
pub(crate) fn spell_can_be_cast_now(
    view: &PlayerView,
    legal: &LegalActions,
    id: ObjectId,
    card: CardIdentity,
) -> bool {
    if !legal.castable_once_paid(id) {
        return false;
    }
    let Some(def) = baylee_cards::by_index(card.index) else {
        return true;
    };
    let Some(f) = def.faces.get(usize::from(card.face)) else {
        return true;
    };
    let spells = def.abilities_for_face(usize::from(card.face));
    if crate::optional::timing_closed(view, spells) {
        return false;
    }
    let agent = HeuristicAgent::new(crate::AIProfile::default());
    let me = resource_player(view);
    f.mandatory_additional_costs
        .iter()
        .all(|part| mandatory_part_readable(view, &agent, me, id, part))
}

fn can_tap_other_helper(
    agent: &HeuristicAgent,
    id: ObjectId,
    o: &baylee_view::PublicObject,
) -> bool {
    if agent.profile.plays(crate::AIProfile::STATION_ACTIVATION) {
        o.id != id && !o.status.contains(baylee_view::ObjectStatus::TAPPED)
    } else {
        !o.status.contains(baylee_view::ObjectStatus::TAPPED)
            && (!o.summoning_sick
                || !o.types.contains(TypeSet::CREATURE)
                || o.keywords & KeywordSet::HASTE.bits() != 0)
    }
}

#[allow(clippy::too_many_lines)]
fn mandatory_part_readable(
    view: &PlayerView,
    agent: &HeuristicAgent,
    me: baylee_core::ids::PlayerId,
    id: ObjectId,
    part: &baylee_cards_dsl::CostPart,
) -> bool {
    match part {
        baylee_cards_dsl::CostPart::Sacrifice(filter)
        | baylee_cards_dsl::CostPart::ReturnToHand(filter)
        | baylee_cards_dsl::CostPart::ExilePermanent(filter)
        | baylee_cards_dsl::CostPart::PutCounterOnOther { filter, .. } => {
            view.battlefield_of(me).any(|o| {
                o.id != id
                    && agent.filter_matches(
                        filter,
                        view,
                        o,
                        baylee_cards_dsl::ZoneRef::Battlefield,
                        Some(id),
                    ) != Some(false)
            })
        }
        baylee_cards_dsl::CostPart::TapOther(filter) => view.battlefield_of(me).any(|o| {
            can_tap_other_helper(agent, id, o)
                && agent.filter_matches(
                    filter,
                    view,
                    o,
                    baylee_cards_dsl::ZoneRef::Battlefield,
                    Some(id),
                ) != Some(false)
        }),
        baylee_cards_dsl::CostPart::Discard(_)
        | baylee_cards_dsl::CostPart::DiscardRandom
        | baylee_cards_dsl::CostPart::ExileFromHand(_) => hand(view).iter().any(|c| c.id != id),
        baylee_cards_dsl::CostPart::ExileTopOfLibrary(n)
        | baylee_cards_dsl::CostPart::Do(baylee_cards_dsl::CostDeed::Mill(n)) => view
            .seat(me)
            .is_some_and(|s| s.library_count >= u32::from(*n)),
        baylee_cards_dsl::CostPart::PayEnergy(n) => view.seat(me).is_some_and(|s| s.energy >= *n),
        baylee_cards_dsl::CostPart::MoveCard(moved) => {
            use baylee_cards_dsl::{CostFrom, ZoneRef};
            let fits = |o: &baylee_view::PublicObject, zone| {
                o.id != id
                    && agent.filter_matches(moved.filter, view, o, zone, Some(id)) != Some(false)
            };
            let own = usize::from(me.get());
            match moved.from {
                CostFrom::YourGraveyard => view
                    .graveyards
                    .get(own)
                    .is_some_and(|g| g.iter().any(|o| fits(o, ZoneRef::Graveyard))),
                CostFrom::AnyGraveyard => view
                    .graveyards
                    .iter()
                    .flatten()
                    .any(|o| fits(o, ZoneRef::Graveyard)),
                CostFrom::Exile | CostFrom::ExiledWithThis => {
                    view.exile.iter().flatten().any(|o| fits(o, ZoneRef::Exile))
                }
                CostFrom::YourHand => hand(view).iter().any(|c| c.id != id),
                CostFrom::YourSpells => view
                    .stack
                    .iter()
                    .any(|o| o.controller == me && fits(o, ZoneRef::Stack)),
            }
        }
        baylee_cards_dsl::CostPart::ExileFromGraveyard(filter) => {
            view.graveyards.get(usize::from(me.get())).is_some_and(|g| {
                g.iter().any(|o| {
                    o.id != id
                        && agent.filter_matches(
                            filter,
                            view,
                            o,
                            baylee_cards_dsl::ZoneRef::Graveyard,
                            Some(id),
                        ) != Some(false)
                })
            })
        }
        baylee_cards_dsl::CostPart::PayLife(n) => {
            view.seat(me).is_none_or(|s| s.life >= i32::from(*n))
        }
        baylee_cards_dsl::CostPart::DealDamageToYou(n) => {
            view.seat(me).is_none_or(|s| s.life > i32::from(*n))
        }
        baylee_cards_dsl::CostPart::Forage => {
            let has_food = view.battlefield.iter().any(|o| {
                o.controller == me
                    && o.id != id
                    && o.subtypes
                        .contains(baylee_core::generated::subtypes::artifact::FOOD)
            });
            let gy_cards = view
                .graveyards
                .get(usize::from(me.get()))
                .map_or(0, |g| g.iter().filter(|o| o.id != id).count());
            has_food || gy_cards >= 3
        }
        baylee_cards_dsl::CostPart::RevealFromHand(filter) => hand(view)
            .iter()
            .any(|c| c.id != id && crate::worth::hand_matches(filter, c) != Some(false)),
        baylee_cards_dsl::CostPart::Behold(filter)
        | baylee_cards_dsl::CostPart::BeholdAndExile(filter) => {
            view.battlefield_of(me).any(|o| {
                o.id != id
                    && agent.filter_matches(
                        filter,
                        view,
                        o,
                        baylee_cards_dsl::ZoneRef::Battlefield,
                        Some(id),
                    ) != Some(false)
            }) || hand(view)
                .iter()
                .any(|c| c.id != id && crate::worth::hand_matches(filter, c) != Some(false))
        }
        baylee_cards_dsl::CostPart::Either(a, b) => {
            let branch_ok = |sub: &baylee_cards_dsl::Cost| {
                sub.parts
                    .iter()
                    .all(|p| mandatory_part_readable(view, agent, me, id, p))
            };
            branch_ok(a) || branch_ok(b)
        }
        _ => true,
    }
}

/// Mandatory additional mana owed when a face's `behold_or_pay` or
/// `CostPart::Either` has no non-mana branch payable on the current view
/// (mirroring `baylee_engine::casting::face_additional_mana_floor`, CR 118.8,
/// 119.4).
pub(crate) fn mandatory_mana_floor(
    view: &PlayerView,
    id: ObjectId,
    face: &FaceDef,
) -> baylee_core::mana::ManaCost {
    let mut extra = baylee_core::mana::ManaCost::ZERO;
    // Most faces have neither, and the client asks this for every card it
    // lights: the agent below is not built for them.
    if face.behold_or_pay.is_none()
        && !face
            .mandatory_additional_costs
            .iter()
            .any(|part| matches!(part, baylee_cards_dsl::CostPart::Either(..)))
    {
        return extra;
    }
    let agent = HeuristicAgent::new(crate::AIProfile::default());
    let me = resource_player(view);
    if let Some(behold) = face.behold_or_pay
        && !mandatory_part_readable(
            view,
            &agent,
            me,
            id,
            &baylee_cards_dsl::CostPart::Behold(behold.filter),
        )
    {
        extra = extra.combine(&behold.cost);
    }
    for part in face.mandatory_additional_costs {
        if let baylee_cards_dsl::CostPart::Either(a, b) = part {
            let a_ok = a
                .parts
                .iter()
                .all(|p| mandatory_part_readable(view, &agent, me, id, p));
            let b_ok = b
                .parts
                .iter()
                .all(|p| mandatory_part_readable(view, &agent, me, id, p));
            match (a_ok, b_ok) {
                (true, false) => extra = extra.combine(&a.mana),
                (false, true) => extra = extra.combine(&b.mana),
                (true, true)
                    if a.mana != baylee_core::mana::ManaCost::ZERO
                        && b.mana != baylee_core::mana::ManaCost::ZERO =>
                {
                    extra = extra.combine(if a.mana.cmc() <= b.mana.cmc() {
                        &a.mana
                    } else {
                        &b.mana
                    });
                }
                _ => {}
            }
        }
    }
    extra
}

/// Costs visible from the card and public commander/graveyard bookkeeping.
///
/// A card cast from a graveyard is priced at what the view says its
/// flashback costs, not at what the face prints: the two are the same for
/// a granted flashback and differ for a printed one (CR 702.34a).
fn spell_cost(view: &PlayerView, id: ObjectId, face: &FaceDef) -> baylee_core::mana::ManaCost {
    let mut cost = view
        .object(id)
        .and_then(|o| o.flashback)
        .unwrap_or(face.mana_cost);
    let floor = mandatory_mana_floor(view, id, face);
    if floor != baylee_core::mana::ManaCost::ZERO {
        cost = cost.combine(&floor);
    }
    if view
        .command
        .get(usize::from(view.seat.get()))
        .is_some_and(|cards| cards.iter().any(|o| o.id == id))
    {
        let casts = view
            .seat(view.seat)
            .and_then(|s| s.commanders.iter().find(|c| c.object == id))
            .map_or(0, |c| c.casts);
        cost = cost.with_more_generic(casts.saturating_mul(2));
    }
    if face.delve {
        cost = less_delve(view, id, cost);
    }
    cost
}

/// The price a spell is planned toward, and whether it has to be floating
/// before the cast. X is the largest the sources can make. A kicker is
/// aimed for when it fits the budget, and cast only once floating, as with X:
/// the engine asks the kicker question with no window to tap anything more.
/// So are multikicker and replicate, as many payments as the budget and the
/// sources cover, and buyback where the card is worth the mana
/// ([`buyback_price`]): each is answered out of what is floating.
fn aim(
    view: &PlayerView,
    legal: &LegalActions,
    card: CardIdentity,
    face: &FaceDef,
    cost: baylee_core::mana::ManaCost,
    sources: &[Source],
    budget: u32,
) -> (baylee_core::mana::ManaCost, bool) {
    let Some(seat) = view.seat(resource_player(view)) else {
        return (cost, false);
    };
    let pool = &seat.mana_pool;
    if cost.has_variable() {
        let effects = spell_effects(card);
        let available = pool.total() + sources.iter().map(|s| u64::from(s.amount)).sum::<u64>();
        let x = (1..=u32::try_from(available).unwrap_or(u32::MAX).min(50))
            .rev()
            .find_map(|x| {
                let draws = crate::optional::self_draws(view, effects, x);
                if draws > 0 && draws >= seat.library_count {
                    return None;
                }
                let cost = cost.with_x(x);
                manaplan::plan_frozen(&cost, pool, sources)
                    .is_some()
                    .then_some(cost)
            })
            .unwrap_or_else(|| cost.with_x(0));
        return (x, true);
    }
    let fits = |net: &baylee_core::mana::ManaCost| {
        net.cmc() <= budget && manaplan::plan_frozen(net, pool, sources).is_some()
    };
    if let Some(min_kicked) =
        kicked_price(view, Some(card), face, spell_effects(card), cost, sources).filter(fits)
    {
        if face.additional_costs.iter().any(|c| c.mana.has_variable()) {
            return (
                variable_kicker_aim(
                    view,
                    card,
                    face,
                    cost,
                    pool,
                    sources,
                    budget,
                    seat.library_count,
                )
                .unwrap_or(min_kicked),
                true,
            );
        }
        return (min_kicked, true);
    }
    if face.additional_costs.len() > 1 {
        let effects = spell_effects(card);
        if let Some(net) = (0..face.additional_costs.len().min(8))
            .filter_map(|idx| {
                kicker_option_price(
                    view,
                    Some(card),
                    face,
                    effects,
                    cost,
                    u8::try_from(idx).ok()?,
                    face.additional_costs[idx],
                )
            })
            .find(fits)
        {
            return (net, true);
        }
    }
    let effects = spell_effects(card);
    if let Some(net) = face.multikicker.and_then(|each| {
        (1..=budget.min(50))
            .rev()
            .filter(|n| kicks_safely(view, effects, *n, seat.library_count))
            .map(|n| cost.combine_n(&each, n))
            .find(fits)
    }) {
        return (net, true);
    }
    if let Some(net) = optional_cost_price(view, Some(card), face, effects, cost).filter(fits) {
        return (net, true);
    }
    if let Some(net) = buyback_price(view, legal, card, face, cost, budget).filter(fits) {
        return (net, true);
    }
    // Every printed replicate cost is mana, so no more payments fit than
    // the budget has mana.
    face.replicate
        .and_then(|each| {
            (1..=budget.min(50))
                .rev()
                .map(|n| cost.combine_n(&each, n))
                .find(fits)
        })
        .map_or((cost, false), |net| (net, true))
}

/// Whether kicking a spell `times` times leaves a card to draw: a spell that
/// draws for each kick would otherwise draw this seat out of the game.
fn kicks_safely(view: &PlayerView, effects: &[Effect], times: u32, library: u32) -> bool {
    let draws = crate::optional::self_draws(view, effects, times);
    draws == 0 || draws < library
}

#[allow(clippy::too_many_arguments)]
fn variable_kicker_aim(
    view: &PlayerView,
    card: CardIdentity,
    face: &FaceDef,
    cost: baylee_core::mana::ManaCost,
    pool: &baylee_view::ManaPoolView,
    sources: &[Source],
    budget: u32,
    library_count: u32,
) -> Option<baylee_core::mana::ManaCost> {
    let effects = spell_effects(card);
    let extra_mana = face
        .additional_costs
        .iter()
        .fold(baylee_core::mana::ManaCost::ZERO, |total, c| {
            total.combine(&c.mana)
        });
    let available = pool.total() + sources.iter().map(|s| u64::from(s.amount)).sum::<u64>();
    (1..=u32::try_from(available).unwrap_or(u32::MAX).min(50))
        .rev()
        .find_map(|x| {
            let draws = crate::optional::self_draws(view, effects, x);
            if draws > 0 && draws >= library_count {
                return None;
            }
            let candidate = cost.combine(&extra_mana.with_x(x));
            (candidate.cmc() <= budget
                && manaplan::plan_frozen(&candidate, pool, sources).is_some())
            .then_some(candidate)
        })
}

/// A seat pays life for a buyback only while this much stays.
const BUYBACK_LIFE_FLOOR: i32 = 10;

/// The lands a seat keeps on the table: below this a land sacrificed for a
/// buyback costs more than the card comes back for.
const BUYBACK_LANDS_KEPT: usize = 5;

/// Whether a buyback cost's parts are worth having `card` back (CR 702.27a).
///
/// The card is worth about what it costs again, so the parts are judged
/// against what they take. Life is paid while plenty stays. A land goes only
/// once there are more than the seat needs. A discard takes the lands in hand
/// past the one the seat can play this turn, and a random one is asked only
/// when it would land on such a card at least half the time. A part this list
/// does not know is not paid.
fn buyback_parts_worth(view: &PlayerView, parts: &[CostPart], card: CardIdentity) -> bool {
    let player = resource_player(view);
    let Some(seat) = view.seat(player) else {
        return false;
    };
    let lands = view
        .battlefield_of(player)
        .filter(|o| o.types.contains(TypeSet::LAND))
        .count();
    let others: Vec<_> = hand(view)
        .iter()
        .filter(|held| held.card.index != card.index)
        .collect();
    let spare = others
        .iter()
        .filter(|held| face(held.card).is_some_and(|f| f.types.contains(TypeSet::LAND)))
        .count()
        .saturating_sub(1);
    let discards = parts
        .iter()
        .filter(|part| matches!(part, CostPart::Discard(_)))
        .count();
    let life: i32 = parts
        .iter()
        .map(|part| match part {
            CostPart::PayLife(n) => i32::from(*n),
            _ => 0,
        })
        .sum();
    seat.life - life >= BUYBACK_LIFE_FLOOR.min(seat.life)
        && parts.iter().all(|part| match part {
            CostPart::PayLife(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::RevealFromHand(_) => true,
            CostPart::PutCounterOnOther { filter, kind, n } => {
                view.battlefield_of(view.seat).any(|o| {
                    let survives = *kind != baylee_cards_dsl::CounterKind::M1M1
                        || i32::from(o.toughness.unwrap_or(0)) > i32::from(*n)
                        || (o.token.is_some() && o.power.unwrap_or(0) <= 1);
                    survives && o.types.contains(TypeSet::CREATURE) && {
                        let agent = HeuristicAgent::new(crate::AIProfile::default());
                        agent.filter_matches(
                            filter,
                            view,
                            o,
                            baylee_cards_dsl::ZoneRef::Battlefield,
                            None,
                        ) != Some(false)
                    }
                })
            }
            CostPart::Sacrifice(_) => lands > BUYBACK_LANDS_KEPT,
            CostPart::Discard(_) => spare >= discards,
            CostPart::DiscardRandom => !others.is_empty() && 2 * spare >= others.len(),
            _ => false,
        })
}

/// What `cost` becomes with the buyback paid, when that is worth planning.
///
/// `None` for a cost with no mana to float, for parts not worth paying, and
/// when the mana it takes would stop this seat casting something else in hand
/// it could otherwise afford: a Capsize brought back is not a creature played.
fn buyback_price(
    view: &PlayerView,
    legal: &LegalActions,
    card: CardIdentity,
    face: &FaceDef,
    cost: baylee_core::mana::ManaCost,
    budget: u32,
) -> Option<baylee_core::mana::ManaCost> {
    let buyback = face.buyback?;
    let mana = buyback.mana.with_less_generic(legal.buyback_less);
    if mana == baylee_core::mana::ManaCost::ZERO || !buyback_parts_worth(view, buyback.parts, card)
    {
        return None;
    }
    let spare = budget.saturating_sub(cost.cmc());
    let left = spare.saturating_sub(mana.cmc());
    let crowded = hand(view)
        .iter()
        .filter(|held| held.card.index != card.index)
        .filter_map(|held| self::face(held.card))
        .filter(|other| !other.types.contains(TypeSet::LAND))
        .map(|other| other.mana_cost.with_x(0).cmc())
        .any(|price| price > left && price <= spare);
    (!crowded).then(|| cost.combine(&mana))
}

/// The answer to `YesNoPrompt::Buyback`: yes when the floating pool covers the
/// whole price, the question's `mana` beside the spell's own, and the parts
/// are worth paying. The engine would open a window for mana that is short,
/// but the planner already said what it wanted to spend ([`buyback_price`]):
/// whatever it floated is what it means to pay.
pub(crate) fn buys_back(
    view: &PlayerView,
    context: &baylee_engine::engine::DecisionContext<'_>,
    mana: baylee_core::mana::ManaCost,
) -> bool {
    let (Some(id), Some(cost), Some(seat)) = (
        context.source,
        context.cost,
        view.seat(resource_player(view)),
    ) else {
        return false;
    };
    let Some(card) = identity(view, id) else {
        return false;
    };
    face(card)
        .and_then(|f| f.buyback)
        .is_some_and(|buyback| buyback_parts_worth(view, buyback.parts, card))
        && manaplan::plan_frozen(&cost.with_x(context.x).combine(&mana), &seat.mana_pool, &[])
            .is_some()
}

/// Answer `YesNoPrompt::Bargain` (`CR 702.166`): yes when the caster controls
/// an expendable token (`power <= 1`) or cheap non-mana artifact/enchantment
/// (`mana_value <= 1`).
pub(crate) fn bargains(view: &PlayerView) -> bool {
    let player = resource_player(view);
    view.battlefield_of(player).any(|o| {
        let is_token = o.status.contains(baylee_view::ObjectStatus::TOKEN) || o.token.is_some();
        if is_token {
            return o.power.unwrap_or(0) <= 1;
        }
        o.types
            .intersects(TypeSet::ARTIFACT.union(TypeSet::ENCHANTMENT))
            && !o.types.intersects(TypeSet::CREATURE.union(TypeSet::LAND))
            && o.board_mana.is_none()
            && o.mana_value <= 1
    })
}

/// The answer to `NumberPrompt::Multikicker`: as far as the floating pool
/// reaches, the kick being the better half of the card by design. The engine's
/// maximum is open while a land is left to tap, so the pool is what is asked.
pub(crate) fn multikicks(
    view: &PlayerView,
    context: &baylee_engine::engine::DecisionContext<'_>,
    each: baylee_core::mana::ManaCost,
    min: u32,
    max: u32,
) -> u32 {
    let Some(seat) = view.seat(resource_player(view)) else {
        return min;
    };
    let spell = context
        .cost
        .unwrap_or(baylee_core::mana::ManaCost::ZERO)
        .with_x(context.x);
    (min..=max.min(50))
        .rev()
        .find(|n| {
            kicks_safely(view, context.effects, *n, seat.library_count)
                && manaplan::plan_frozen(&spell.combine_n(&each, *n), &seat.mana_pool, &[])
                    .is_some()
        })
        .unwrap_or(min)
}

/// Answer `NumberPrompt::Squad` (`CR 702.157a`): pay as many times as the
/// floating mana pool and safe life buffer cover when there are no destructive
/// sacrifice/discard parts; otherwise pay once if the parts are expendable.
pub(crate) fn squads(
    view: &PlayerView,
    context: &baylee_engine::engine::DecisionContext<'_>,
    each: baylee_core::mana::ManaCost,
    parts: baylee_engine::choice::BuybackParts,
    min: u32,
    max: u32,
) -> u32 {
    let Some(seat) = view.seat(resource_player(view)) else {
        return min;
    };
    if parts.sacrifices > 0 || parts.discards > 0 || parts.random_discards > 0 {
        return min;
    }
    let spell = context
        .cost
        .unwrap_or(baylee_core::mana::ManaCost::ZERO)
        .with_x(context.x);
    (min..=max.min(20))
        .rev()
        .find(|&n| {
            let life_owed = i64::from(parts.life) * i64::from(n);
            (life_owed == 0 || i64::from(seat.life) > life_owed + 5)
                && (each == baylee_core::mana::ManaCost::ZERO
                    || manaplan::plan_frozen(&spell.combine_n(&each, n), &seat.mana_pool, &[])
                        .is_some())
        })
        .unwrap_or(min)
}

/// Answer `YesNoPrompt::Offspring` (`CR 702.175a`): accept when the floating
/// mana pool and life buffer cover the additional cost without sacrificing or
/// discarding cards.
pub(crate) fn offsprings(
    view: &PlayerView,
    context: &baylee_engine::engine::DecisionContext<'_>,
    cost: baylee_core::mana::ManaCost,
    parts: baylee_engine::choice::BuybackParts,
) -> bool {
    let Some(seat) = view.seat(resource_player(view)) else {
        return false;
    };
    if parts.sacrifices > 0 || parts.discards > 0 || parts.random_discards > 0 {
        return false;
    }
    if parts.life > 0 && i64::from(seat.life) <= i64::from(parts.life) + 5 {
        return false;
    }
    let spell = context
        .cost
        .unwrap_or(baylee_core::mana::ManaCost::ZERO)
        .with_x(context.x);
    manaplan::plan_frozen(&spell.combine(&cost), &seat.mana_pool, &[]).is_some()
}

/// Answer `YesNoPrompt::Casualty` (`CR 702.153a`): accept when the caster
/// controls an expendable creature (a token or cheap creature) whose projected
/// power meets `min_power`.
pub(crate) fn casualties(view: &PlayerView, min_power: u8) -> bool {
    let player = resource_player(view);
    let needed = i16::from(min_power);
    view.battlefield_of(player).any(|obj| {
        obj.types.contains(TypeSet::CREATURE)
            && obj.power.unwrap_or(0) >= needed
            && (obj.status.contains(baylee_view::ObjectStatus::TOKEN)
                || obj.token.is_some()
                || obj.mana_value <= 2)
    })
}

/// Answer `YesNoPrompt::Conspire` (`CR 702.78a`): accept when the caster
/// controls at least two untapped non-mana creatures sharing a color with the
/// spell being cast.
pub(crate) fn conspires(
    view: &PlayerView,
    context: &baylee_engine::engine::DecisionContext<'_>,
) -> bool {
    let Some(spell) = context.source else {
        return false;
    };
    let spell_colors = view
        .object(spell)
        .map(|o| o.colors)
        .or_else(|| {
            identity(view, spell)
                .and_then(face)
                .map(|f| f.mana_cost.colors())
        })
        .unwrap_or(baylee_core::color::ColorSet::EMPTY);
    if spell_colors.is_empty() {
        return false;
    }
    let player = resource_player(view);
    view.battlefield_of(player)
        .filter(|obj| {
            obj.types.contains(TypeSet::CREATURE)
                && !obj.status.contains(baylee_view::ObjectStatus::TAPPED)
                && !obj.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
                && obj.board_mana.is_none()
                && obj.colors.intersects(spell_colors)
        })
        .take(2)
        .count()
        >= 2
}

/// Answer `YesNoPrompt::Tribute` (`CR 702.104a`): pay tribute only when the
/// entering permanent has a `TributeWasNotPaid` punishment and `counters <= 2`.
pub(crate) fn pays_tribute(view: &PlayerView, permanent: ObjectId, counters: u16) -> bool {
    if counters > 2 {
        return false;
    }
    let Some(card) = identity(view, permanent) else {
        return false;
    };
    let Some(def) = baylee_cards::by_index(card.index) else {
        return false;
    };
    def.abilities_for_face(usize::from(card.face))
        .iter()
        .any(|ab| {
            matches!(
                ab,
                AbilityDef::Triggered {
                    condition: Some(baylee_cards_dsl::Condition::TributeWasNotPaid),
                    ..
                }
            )
        })
}

impl HeuristicAgent {
    fn splice_picks(
        view: &PlayerView,
        context: &baylee_engine::engine::DecisionContext<'_>,
        ranked: &mut Vec<ObjectId>,
        min: u8,
        max: u8,
    ) -> usize {
        let Some(seat) = view.seat(resource_player(view)) else {
            return usize::from(min);
        };
        let base = context
            .cost
            .unwrap_or(baylee_core::mana::ManaCost::ZERO)
            .with_x(context.x);
        ranked.retain(|&id| {
            let Some(card) = identity(view, id) else {
                return false;
            };
            let Some(def) = baylee_cards::by_index(card.index) else {
                return false;
            };
            def.abilities_for_face(usize::from(card.face))
                .iter()
                .find_map(|ab| match ab {
                    AbilityDef::Splice { cost, .. } => Some(cost),
                    _ => None,
                })
                .is_some_and(|cost| {
                    cost.parts.is_empty()
                        && manaplan::plan_frozen(&base.combine(&cost.mana), &seat.mana_pool, &[])
                            .is_some()
                })
        });
        usize::from(min).max(ranked.len().min(usize::from(max.min(1))))
    }

    fn cipher_encode_picks(view: &PlayerView, ranked: &mut [ObjectId], max: u8) -> usize {
        ranked.sort_by_key(|id| {
            let score = view.object(*id).map_or(0_i64, |o| {
                let evasive = i64::from(
                    o.keywords
                        & KeywordSet::FLYING
                            .union(KeywordSet::UNBLOCKABLE)
                            .union(KeywordSet::MENACE)
                            .union(KeywordSet::SHADOW)
                            .union(KeywordSet::HEXPROOF)
                            .bits()
                        != 0,
                ) * 400;
                evasive + Self::permanent_worth(view, o)
            });
            (std::cmp::Reverse(score), *id)
        });
        usize::from(max.min(1))
    }

    fn champion_picks(view: &PlayerView, ranked: &mut [ObjectId], max: u8) -> usize {
        ranked.sort_by_key(|id| {
            (
                view.object(*id)
                    .map_or(0, |o| Self::permanent_worth(view, o)),
                *id,
            )
        });
        usize::from(max.min(1))
    }
}

/// Answer `YesNoPrompt::Gift` (`CR 702.174a`): accept when promising the gift
/// decks an empty-library opponent or when the spell/board gift payoff outweighs
/// the gift handed to an opponent.
pub(crate) fn promises_gift(
    view: &PlayerView,
    context: &baylee_engine::engine::DecisionContext<'_>,
    kind: baylee_cards_dsl::GiftKind,
) -> bool {
    use baylee_cards_dsl::{GiftKind, PlayerRel, Trigger};
    let player = resource_player(view);
    let opponents: Vec<_> = view
        .seats
        .iter()
        .filter(|s| !s.has_lost() && s.player != player)
        .collect();
    if opponents.is_empty() {
        return false;
    }
    if kind == GiftKind::Card && opponents.iter().any(|s| s.library_count == 0) {
        return true;
    }
    let gift_cost: i64 = match kind {
        GiftKind::Food => 100,
        GiftKind::TappedFish => 110,
        GiftKind::Treasure => 150,
        GiftKind::Card => 220,
        GiftKind::Octopus => 750,
        GiftKind::ExtraTurn => return false,
    };
    let triggered_payoffs = view
        .battlefield_of(player)
        .filter(|obj| {
            crate::activate::printed_list(obj).iter().any(|ab| {
                matches!(
                    ab,
                    AbilityDef::Triggered {
                        trigger: Trigger::GaveGift(
                            PlayerRel::You | PlayerRel::ActivePlayer | PlayerRel::EachPlayer
                        ),
                        ..
                    }
                )
            })
        })
        .count();
    let mut upside = i64::try_from(triggered_payoffs).unwrap_or(0) * 220;
    upside += gift_effects_upside(context.effects);
    if let Some(card) = context.source.and_then(|id| identity(view, id)) {
        upside += gift_card_upside(card, context.effects.is_empty());
    }
    upside >= gift_cost
}

fn gift_effects_upside(fx: &[Effect]) -> i64 {
    let mut total = 0_i64;
    for e in fx {
        match e {
            Effect::IfCondition {
                condition: baylee_cards_dsl::Condition::GiftWasPromised,
                then,
                otherwise,
            } => {
                if !then.is_empty() || !otherwise.is_empty() {
                    total += 220;
                }
            }
            Effect::IfCondition {
                then, otherwise, ..
            } => {
                total += gift_effects_upside(then) + gift_effects_upside(otherwise);
            }
            Effect::MayDo { effects } => {
                total += gift_effects_upside(effects);
            }
            _ => {}
        }
    }
    total
}

/// What a promised gift adds to the number of targets ("if the gift was
/// promised, instead return two target cards"), each at the worth of a clause
/// the gift adds.
fn gift_targets_upside(reqs: [Option<baylee_cards_dsl::TargetReq>; 3]) -> i64 {
    use baylee_cards_dsl::{Amount, Condition};
    let more: i64 = reqs
        .into_iter()
        .flatten()
        .filter_map(baylee_cards_dsl::TargetReq::counted_bounds)
        .map(|(_, most)| match most {
            Amount::IfCondition {
                condition: Condition::GiftWasPromised,
                then: Amount::Fixed(with),
                otherwise: Amount::Fixed(without),
            } => i64::from(*with) - i64::from(*without),
            _ => 0,
        })
        .sum();
    more.max(0) * 220
}

fn gift_card_upside(card: CardIdentity, include_spell_fx: bool) -> i64 {
    use baylee_cards_dsl::{Condition, EnterModifier};
    let Some(def) = baylee_cards::by_index(card.index) else {
        return 0;
    };
    let mut upside = 0_i64;
    if let Some(f) = def.faces.get(usize::from(card.face)) {
        for m in f.enter_modifiers {
            if matches!(
                m,
                EnterModifier::WithCountersIf {
                    condition: Condition::GiftWasPromised,
                    ..
                }
            ) {
                upside += 220;
            }
        }
    }
    for ab in def.abilities_for_face(usize::from(card.face)) {
        if let AbilityDef::Spell {
            targets,
            second_targets,
            third_targets,
            ..
        } = ab
        {
            upside += gift_targets_upside([*targets, *second_targets, *third_targets]);
        }
        match ab {
            AbilityDef::Spell { effects, .. } if include_spell_fx => {
                upside += gift_effects_upside(effects);
            }
            AbilityDef::ModalSpell { modes, .. } | AbilityDef::Modal { modes, .. } => {
                for mode in *modes {
                    upside += gift_effects_upside(mode.effects);
                }
            }
            AbilityDef::Triggered {
                condition: Some(Condition::GiftWasPromised),
                ..
            } => upside += 220,
            AbilityDef::Triggered { effects, .. } => upside += gift_effects_upside(effects),
            _ => {}
        }
    }
    upside
}

/// Whether casting `face` at the X `cost` pays for puts a creature onto
/// the battlefield with no toughness, where it dies at once (CR 704.5f).
///
/// Shifting Wall and Walking Ballista are 0/0 and have only the counters X
/// gives them, and a seat with no mana to spend names X = 0 — the one X it
/// can pay. Cast that way they did nothing but die, and where the card came
/// back to be cast again the seat cast it again, for as long as the game
/// ran (self-play mac-d001, games 26229 and 49723).
fn stillborn(
    face: &FaceDef,
    printed: &baylee_core::mana::ManaCost,
    cost: &baylee_core::mana::ManaCost,
) -> bool {
    printed.has_variable()
        && cost.cmc() == printed.with_x(0).cmc()
        && face.types.contains(TypeSet::CREATURE)
        && face.toughness.is_some_and(|t| t <= 0)
}

/// The effects of the spell ability on the face `card` names.
fn spell_effects(card: CardIdentity) -> &'static [Effect] {
    baylee_cards::by_index(card.index)
        .and_then(|d| {
            d.abilities_for_face(usize::from(card.face))
                .iter()
                .find_map(|a| match a {
                    AbilityDef::Spell { effects, .. } => Some(*effects),
                    _ => None,
                })
        })
        .unwrap_or(&[])
}

/// What `cost` becomes with the face's optional additional costs paid, less
/// what the convoke-style help will pay; `None` when they are not to be paid.
///
/// Kicker (CR 702.33a) and "you may waterbend" (CR 701.67a) are one question
/// to the engine, `YesNoPrompt::Kicker`, and one answer here, asked twice: by
/// the planner, so the mana is floating before the cast, and by the question
/// itself, which the engine pays out of the pool alone — a yes the pool
/// cannot cover loses the whole cast (CR 601.2h), where a no loses only the
/// bonus. The kicked half is the better one by design, so it is paid whenever
/// it can be, unless it would draw the library out.
///
/// The help is a waterbend's: every untapped creature and artifact not already
/// counted as a mana source, because the tap question is answered by tapping
/// as many as it allows, and no more than the waterbend cost's own generic
/// mana, which is all they may pay for (CR 701.67b). Uncapped, eight bodies
/// read as `{7}{U}{U}` less eight; the engine takes six, and a yes over
/// `{U}{U}` floating lost the whole cast. A cost with a non-mana part is never
/// paid: nothing reads one yet.
#[allow(clippy::too_many_lines)] // per-part worth checks across optional additional costs
fn kicker_parts_worth(view: &PlayerView, parts: &[CostPart], card: Option<CardIdentity>) -> bool {
    if parts.is_empty() {
        return true;
    }
    let Some(card) = card else {
        return false;
    };
    let player = resource_player(view);
    let Some(seat) = view.seat(player) else {
        return false;
    };
    let agent = HeuristicAgent::new(crate::AIProfile::default());
    let lands = view
        .battlefield_of(player)
        .filter(|o| o.types.contains(TypeSet::LAND))
        .count();
    let others: Vec<_> = hand(view)
        .iter()
        .filter(|held| held.card.index != card.index)
        .collect();
    let spare = others
        .iter()
        .filter(|held| face(held.card).is_some_and(|f| f.types.contains(TypeSet::LAND)))
        .count()
        .saturating_sub(1);
    let discards = parts
        .iter()
        .filter(|part| matches!(part, CostPart::Discard(_)))
        .count();
    let returns = parts
        .iter()
        .filter(|part| matches!(part, CostPart::ReturnToHand(_)))
        .count();
    let sacrifices = parts
        .iter()
        .filter(|part| matches!(part, CostPart::Sacrifice(_)))
        .count();
    let life: i32 = parts
        .iter()
        .map(|part| match part {
            CostPart::PayLife(n) => i32::from(*n),
            _ => 0,
        })
        .sum();
    seat.life - life >= BUYBACK_LIFE_FLOOR.min(seat.life)
        && parts.iter().all(|part| match part {
            CostPart::PayLife(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::RevealFromHand(_) => true,
            CostPart::PutCounterOnOther { filter, kind, n } => {
                view.battlefield_of(view.seat).any(|o| {
                    let survives = *kind != baylee_cards_dsl::CounterKind::M1M1
                        || i32::from(o.toughness.unwrap_or(0)) > i32::from(*n)
                        || (o.token.is_some() && o.power.unwrap_or(0) <= 1);
                    survives && o.types.contains(TypeSet::CREATURE) && {
                        let agent = HeuristicAgent::new(crate::AIProfile::default());
                        agent.filter_matches(
                            filter,
                            view,
                            o,
                            baylee_cards_dsl::ZoneRef::Battlefield,
                            None,
                        ) != Some(false)
                    }
                })
            }
            CostPart::Sacrifice(filter) => {
                let matching = view
                    .battlefield_of(player)
                    .filter(|o| {
                        agent.filter_matches(
                            filter,
                            view,
                            o,
                            baylee_cards_dsl::ZoneRef::Battlefield,
                            None,
                        ) == Some(true)
                    })
                    .count();
                matching >= sacrifices
                    && lands > BUYBACK_LANDS_KEPT.min(lands.saturating_add(1))
                    && (lands > BUYBACK_LANDS_KEPT
                        || view.battlefield_of(player).any(|o| {
                            !o.types.contains(TypeSet::LAND)
                                && o.token.is_some()
                                && agent.filter_matches(
                                    filter,
                                    view,
                                    o,
                                    baylee_cards_dsl::ZoneRef::Battlefield,
                                    None,
                                ) == Some(true)
                        }))
            }
            CostPart::ReturnToHand(filter) => {
                view.battlefield_of(player)
                    .filter(|o| {
                        agent.filter_matches(
                            filter,
                            view,
                            o,
                            baylee_cards_dsl::ZoneRef::Battlefield,
                            None,
                        ) == Some(true)
                    })
                    .count()
                    >= returns
            }
            CostPart::Discard(_) => spare >= discards,
            CostPart::DiscardRandom => !others.is_empty() && 2 * spare >= others.len(),
            CostPart::Teamwork(total) => crate::teamwork::worth_paying(view, player, *total),
            CostPart::CollectEvidence(mv) => view
                .graveyards
                .get(usize::from(player.get()))
                .is_some_and(|gy| {
                    gy.iter()
                        .map(|o| o.mana_value)
                        .fold(0u32, u32::saturating_add)
                        >= u32::from(*mv)
                }),
            _ => false,
        })
}

fn optional_cost_price(
    view: &PlayerView,
    card: Option<CardIdentity>,
    face: &FaceDef,
    effects: &[Effect],
    cost: baylee_core::mana::ManaCost,
) -> Option<baylee_core::mana::ManaCost> {
    let opt = face.optional_cost?;
    if face.optional_cost_grants_flash
        && card.is_some_and(|card| ordinary_cast_timing_open(view, card, face))
    {
        return None;
    }
    if !kicker_parts_worth(view, opt.parts, card) {
        return None;
    }
    let library = view.seat(resource_player(view))?.library_count;
    let draws: u32 = effects
        .iter()
        .map(|effect| match effect {
            Effect::IfCondition {
                condition: baylee_cards_dsl::Condition::OptionalCostPaid,
                then,
                ..
            } => crate::tactics::meaning(then, 0).draws(view),
            other => crate::tactics::meaning(std::slice::from_ref(other), 0).draws(view),
        })
        .sum();
    if draws >= library {
        return None;
    }
    let extra_mana = if opt.mana.has_variable() {
        opt.mana.with_x(1)
    } else {
        opt.mana
    };
    Some(cost.combine(&extra_mana))
}

pub(crate) fn optional_option_payable_and_worth(
    view: &PlayerView,
    object: ObjectId,
    option_cost: baylee_core::mana::ManaCost,
) -> bool {
    let Some(seat) = view.seat(resource_player(view)) else {
        return false;
    };
    if manaplan::plan_frozen(&option_cost, &seat.mana_pool, &[]).is_none() {
        return false;
    }
    let card = identity(view, object);
    let Some(f) = card.and_then(face) else {
        return false;
    };
    if f.optional_cost_grants_flash
        && card.is_some_and(|card| ordinary_cast_timing_open(view, card, f))
    {
        return false;
    }
    let Some(opt) = f.optional_cost else {
        return false;
    };
    if !kicker_parts_worth(view, opt.parts, card) {
        return false;
    }
    let effects = card.map_or(&[][..], spell_effects);
    let draws: u32 = effects
        .iter()
        .map(|effect| match effect {
            Effect::IfCondition {
                condition: baylee_cards_dsl::Condition::OptionalCostPaid,
                then,
                ..
            } => crate::tactics::meaning(then, 0).draws(view),
            other => crate::tactics::meaning(std::slice::from_ref(other), 0).draws(view),
        })
        .sum();
    draws < seat.library_count
}

fn kicked_price(
    view: &PlayerView,
    card: Option<CardIdentity>,
    face: &FaceDef,
    effects: &[Effect],
    cost: baylee_core::mana::ManaCost,
    sources: &[Source],
) -> Option<baylee_core::mana::ManaCost> {
    let extra = face.additional_costs;
    if extra.is_empty()
        || !extra
            .iter()
            .all(|c| kicker_parts_worth(view, c.parts, card))
    {
        return None;
    }
    let library = view.seat(resource_player(view))?.library_count;
    let draws: u32 = effects
        .iter()
        .map(|effect| match effect {
            Effect::IfKicked { then, .. } => crate::tactics::meaning(then, 0).draws(view),
            other => crate::tactics::meaning(std::slice::from_ref(other), 0).draws(view),
        })
        .sum();
    if draws >= library {
        return None;
    }
    let extra_mana = extra
        .iter()
        .fold(baylee_core::mana::ManaCost::ZERO, |total, c| {
            total.combine(&if c.mana.has_variable() {
                c.mana.with_x(1)
            } else {
                c.mana
            })
        });
    let total = cost.combine(&extra_mana);
    let help = if face.waterbend {
        view.battlefield_of(view.seat)
            .filter(|o| {
                o.types
                    .intersects(TypeSet::CREATURE.union(TypeSet::ARTIFACT))
            })
            .filter(|o| {
                !o.status.contains(baylee_view::ObjectStatus::TAPPED)
                    && !o.status.contains(baylee_view::ObjectStatus::PHASED_OUT)
            })
            .filter(|o| sources.iter().all(|s| s.id != o.id))
            .count()
    } else {
        0
    };
    let help = u32::try_from(help)
        .unwrap_or(u32::MAX)
        .min(extra_mana.generic_total());
    Some(total.with_less_generic(help))
}

/// Marginal price for a single kicker option on a multi-kicker spell, or `None`
/// if its non-mana parts are not worth paying or it would draw out the library.
fn kicker_option_price(
    view: &PlayerView,
    card: Option<CardIdentity>,
    _face: &FaceDef,
    effects: &[Effect],
    cost: baylee_core::mana::ManaCost,
    index: u8,
    extra: baylee_cards_dsl::Cost,
) -> Option<baylee_core::mana::ManaCost> {
    if !kicker_parts_worth(view, extra.parts, card) {
        return None;
    }
    let library = view.seat(resource_player(view))?.library_count;
    let draws: u32 = effects
        .iter()
        .map(|effect| match effect {
            Effect::IfCondition {
                condition: baylee_cards_dsl::Condition::KickedWith(i),
                then,
                ..
            } if *i == index => crate::tactics::meaning(then, 0).draws(view),
            Effect::IfKicked { then, .. } => crate::tactics::meaning(then, 0).draws(view),
            other => crate::tactics::meaning(std::slice::from_ref(other), 0).draws(view),
        })
        .sum();
    if draws >= library {
        return None;
    }
    let extra_mana = if extra.mana.has_variable() {
        extra.mana.with_x(1)
    } else {
        extra.mana
    };
    Some(cost.combine(&extra_mana))
}

/// The answer to `YesNoPrompt::Kicker`: yes when the floating pool covers the
/// kicked price, which [`kicked_price`] says is the only safe yes.
pub(crate) fn kicks(
    view: &PlayerView,
    context: &baylee_engine::engine::DecisionContext<'_>,
) -> bool {
    let (Some(id), Some(cost), Some(seat)) = (
        context.source,
        context.cost,
        view.seat(resource_player(view)),
    ) else {
        return false;
    };
    let card = identity(view, id);
    card.and_then(face)
        .and_then(|f| kicked_price(view, card, f, context.effects, cost.with_x(context.x), &[]))
        .is_some_and(|net| manaplan::plan_frozen(&net, &seat.mana_pool, &[]).is_some())
}

/// The answer to `YesNoPrompt::KickerOption`: checks marginal affordability
/// against `context.cost` (which already includes any earlier accepted kicker)
/// without double-counting prior kickers or non-existent costs.
pub(crate) fn kicks_option(
    view: &PlayerView,
    context: &baylee_engine::engine::DecisionContext<'_>,
    index: u8,
    mana: baylee_core::mana::ManaCost,
    parts: baylee_engine::choice::BuybackParts,
) -> bool {
    let (Some(cost), Some(seat)) = (context.cost, view.seat(resource_player(view))) else {
        return false;
    };
    let card = context.source.and_then(|id| identity(view, id));
    let net = if let Some(face_def) = card.and_then(face) {
        let Some(extra) = face_def.additional_costs.get(usize::from(index)).copied() else {
            return false;
        };
        let mut marginal = extra;
        marginal.mana = mana;
        let Some(net) = kicker_option_price(
            view,
            card,
            face_def,
            context.effects,
            cost.with_x(context.x),
            index,
            marginal,
        ) else {
            return false;
        };
        net
    } else {
        if parts != baylee_engine::choice::BuybackParts::default() {
            return false;
        }
        let add_mana = if mana.has_variable() {
            mana.with_x(1)
        } else {
            mana
        };
        cost.with_x(context.x).combine(&add_mana)
    };
    manaplan::plan_frozen(&net, &seat.mana_pool, &[]).is_some()
}

/// The permanents to tap for a convoke or waterbend question: as few as the
/// floating pool leaves the cost short by, and the ones this seat misses
/// least. CR 702.51a and 701.67a both say "you *may* tap".
///
/// #224: the answer was every permanent offered, whatever was floating, so a
/// convoke cast tapped the whole team and nothing was left to attack or
/// block. The engine takes each tap off a coloured symbol of the creature's
/// colour where it can and off the generic mana otherwise (CR 702.51a), so
/// the count is the smallest one for which the pool pays the rest, asked of
/// the planner [`kicks`] trusts. Without a price to measure against (no
/// context, or a pool no count can cover), it taps as many as it may: an
/// underpaid cast is rolled back whole (CR 601.2h), and an overpaid one costs
/// only the taps.
///
/// Which ones: an artifact before a creature, since it neither attacks nor
/// blocks; on this seat's own turn, a creature that cannot attack yet before
/// one that can; then the smaller body.
pub(crate) fn convoke_taps(
    view: &PlayerView,
    context: &DecisionContext<'_>,
    mut options: Vec<ObjectId>,
    max: u32,
) -> Vec<ObjectId> {
    let max = usize::try_from(max)
        .unwrap_or(usize::MAX)
        .min(options.len());
    options.sort_by_key(|id| {
        view.object(*id)
            .map_or((true, true, i16::MAX, i16::MAX), |o| {
                let creature = o.types.contains(TypeSet::CREATURE);
                (
                    creature,
                    creature && view.is_active(view.seat) && !o.summoning_sick,
                    o.power.unwrap_or(0),
                    o.toughness.unwrap_or(0),
                )
            })
    });
    let needed = taps_needed(view, context, &options[..max]).unwrap_or(max);
    options.truncate(needed);
    options
}

/// The fewest of `taps`, in order, that leave the floating pool able to pay
/// the rest: each pays a coloured symbol of its colour where it can when the
/// spell has convoke (a creature, CR 702.51a), and generic mana otherwise.
///
/// A waterbend face's question comes only once the waterbend was paid
/// (#229), so its cost is part of the total here.
fn taps_needed(
    view: &PlayerView,
    context: &DecisionContext<'_>,
    taps: &[ObjectId],
) -> Option<usize> {
    let pool = &view.seat(resource_player(view))?.mana_pool;
    let mut total = context.cost?.with_x(context.x);
    let spell_face = context
        .source
        .and_then(|id| identity(view, id))
        .and_then(face);
    if let Some(face) = spell_face.filter(|f| f.waterbend) {
        total = face
            .additional_costs
            .iter()
            .fold(total, |total, c| total.combine(&c.mana));
        if face.additional_costs.is_empty()
            && let Some(opt) = face.optional_cost
        {
            total = total.combine(&opt.mana);
        }
    }
    let convoke = spell_face.is_some_and(|f| f.convoke);
    let colors: Vec<baylee_core::color::ColorSet> = taps
        .iter()
        .map(|id| {
            view.object(*id)
                .filter(|o| convoke && o.types.contains(TypeSet::CREATURE))
                .map_or(baylee_core::color::ColorSet::EMPTY, |o| o.colors)
        })
        .collect();
    (0..=taps.len()).find(|&n| {
        let (rest, colored) = total.convoked_colored(&colors[..n]);
        let generic = u32::try_from(n).unwrap_or(u32::MAX).saturating_sub(colored);
        manaplan::plan_frozen(&rest.with_less_generic(generic), pool, &[]).is_some()
    })
}

/// Whether a tax is worth paying, asked of what refusing it would do.
///
/// `YesNoPrompt::PayTax` carries a price and not a consequence, and the
/// taxes in this pool are not the same decision. Ward (CR 702.21) reaches
/// the **caster** and counters the spell already on the stack, so refusing
/// it throws away a whole card to keep two mana; cumulative upkeep
/// (CR 702.24a) sacrifices the seat's own permanent, the same trade. A Rhystic tax gives an
/// opponent one card, and that one stays refused: a stateless policy cannot
/// tell mana it has to spare from mana its own curve needs this turn, and a
/// card is the cheaper of the two to give up. The resolving effect is what
/// separates them, and `decision_context` carries it here because the
/// operation that asked has not advanced past itself yet.
///
/// Affordability is the second half and not a formality. A seat that says
/// yes with an empty pool is handed a mana window under CR 605.3a, and a
/// window it cannot fill ends exactly where refusing ended — one question
/// later.
#[allow(clippy::too_many_lines)]
pub(crate) fn pays_tax_as(
    view: &PlayerView,
    price: baylee_core::mana::ManaCost,
    context: &baylee_engine::engine::DecisionContext<'_>,
    profile: crate::AIProfile,
) -> bool {
    // A price rather than a tax — Crystal Rod's "you may pay {1}. If you
    // do, you gain 1 life" — asks the same question the other way round:
    // what paying buys is on a card this seat chose to play, so it is
    // bought whenever the mana is there, unless the reward would draw the
    // library out.
    if context.effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::PlayerMayPayThen { .. }
                | Effect::PlayerMayPayManaThen { .. }
                | Effect::PayAnyNumberOfTimes { .. }
                | Effect::PlayerMayPayThenElse { .. }
                | Effect::PlayerMayPayManaEachThenElse { .. }
                | Effect::PlayerMayPayManaAndLifeEachThenElse { .. }
        )
    }) {
        if context.effects.iter().all(|effect| {
            let (then, otherwise) = effect.branches();
            otherwise.is_empty()
                && !then.is_empty()
                && then.iter().all(|e| matches!(e, Effect::UntapSelf))
        }) && context
            .source
            .and_then(|id| view.object(id))
            .is_some_and(|o| !o.status.contains(baylee_view::ObjectStatus::TAPPED))
        {
            return false;
        }
        let draws: u32 = context
            .effects
            .iter()
            .filter(|effect| {
                matches!(
                    effect,
                    Effect::PlayerMayPayThen { .. }
                        | Effect::PlayerMayPayManaThen { .. }
                        | Effect::PayAnyNumberOfTimes { .. }
                        | Effect::PlayerMayPayThenElse { .. }
                        | Effect::PlayerMayPayManaEachThenElse { .. }
                )
            })
            .map(|effect| {
                let (then, _) = effect.branches();
                crate::optional::self_draws(view, then, context.x)
            })
            .sum();
        if draws > 0
            && view
                .seat(resource_player(view))
                .is_some_and(|s| s.library_count <= draws)
        {
            return false;
        }
        return can_pay(view, &price);
    }
    let refusal_costs_a_card =
        context
            .effects
            .iter()
            .flat_map(payment_unpaid_effects)
            .any(|effect| {
                refusing_costs_a_card(effect)
                    || (profile.plays(crate::AIProfile::PAID_UPKEEPS)
                        && refusing_costs_a_permanent(effect))
            });
    if !refusal_costs_a_card {
        return false;
    }
    let is_upkeep_sacrifice = context
        .effects
        .iter()
        .flat_map(payment_unpaid_effects)
        .any(|effect| matches!(effect, Effect::SacrificeSelf));
    if is_upkeep_sacrifice {
        // "Unless any player pays" asks every seat, and only the permanent's
        // controller loses a card by refusing. Paying to keep an opponent's
        // Icy Prison also keeps whatever it has exiled, this seat's included.
        if context
            .source
            .and_then(|id| view.object(id))
            .is_some_and(|source| source.controller != resource_player(view))
        {
            return false;
        }
        let is_cumulative = context.effects.iter().any(|effect| {
            matches!(
                effect,
                Effect::PlayerMayPayOr {
                    mana: baylee_cards_dsl::Amount::CountersOnSource(
                        baylee_cards_dsl::counters::AGE
                    ),
                    effect: Effect::SacrificeSelf,
                    ..
                }
            )
        });
        if is_cumulative && !hand(view).is_empty() && price.cmc() >= 3 {
            return false;
        }
        let castable_spells: Vec<ManaCost> = hand(view)
            .iter()
            .filter(|c| !c.types.contains(TypeSet::LAND))
            .filter_map(|c| face(c.card).map(|f| f.mana_cost))
            .filter(|cost| can_pay(view, cost))
            .collect();
        if !castable_spells.is_empty() {
            return castable_spells
                .iter()
                .any(|spell| can_pay(view, &price.combine(spell)));
        }
    }
    can_pay(view, &price)
}

/// The consequence of declining a payment, independent of how many players
/// are offered it. Other effects have no unpaid branch to inspect.
fn payment_unpaid_effects(effect: &Effect) -> &[Effect] {
    match effect {
        Effect::PlayerMayPayOr { effect, .. }
        | Effect::PlayerMayPayManaOr { effect, .. }
        | Effect::PlayerMayPayItsManaCostOr { effect, .. } => std::slice::from_ref(effect),
        Effect::AnyPlayerMayPayManaOr { effects, .. }
        | Effect::AnyPlayerMayPayLifeOr { effects, .. } => effects,
        _ => &[],
    }
}

/// Whether what an "unless" does when its price goes unpaid (CR 118.12a)
/// costs the paying seat a card, or as much as one: its spell or ability
/// countered, its own permanent sacrificed, a fifth of its life.
///
/// Read through a sequence, because a counter can come first in one. Power
/// Sink's is "counter it, then tap that player's lands and empty their
/// pool", a `Sequence` starting with `CounterTargetSpell`, and the bare match
/// this replaced saw no counter in it: the house refused even a `{0}` and
/// lost the spell (NEW-15, 3.11.2026).
fn refusing_costs_a_card(effect: &Effect) -> bool {
    match effect {
        Effect::Sequence(effects) => effects.iter().any(refusing_costs_a_card),
        Effect::CounterTargetSpell
        | Effect::CounterTargetSpellToExile
        | Effect::CounterTargetAbility
        | Effect::CounterTargetSpellOrAbility
        // Cumulative upkeep (CR 702.24a) and an upkeep like Phantasmal
        // Forces': unpaid, the permanent that asks is sacrificed, which is a
        // card of the seat's own.
        | Effect::SacrificeSelf
        // Force of Nature's "8 damage to you": a fifth of the seat's life,
        // which the mana is not worth keeping for.
        | Effect::DealDamage {
            target: baylee_cards_dsl::TargetSpec::Player(baylee_cards_dsl::PlayerRel::You),
            ..
        } => true,
        _ => false,
    }
}

/// [`pays_tax_as`] for the house as it was frozen, which reads no later
/// generation's refusals.
#[cfg(test)]
pub(crate) fn pays_tax(
    view: &PlayerView,
    price: baylee_core::mana::ManaCost,
    context: &baylee_engine::engine::DecisionContext<'_>,
) -> bool {
    pays_tax_as(view, price, context, crate::AIProfile::SHARP_2026_11)
}

/// Whether leaving a price unpaid has the seat sacrifice a permanent of its
/// own that is not the one asking ([`crate::AIProfile::PAID_UPKEEPS`]):
/// Demonic Hordes' "sacrifice a land of an opponent's choice", an upkeep
/// that has its controller sacrifice a creature.
fn refusing_costs_a_permanent(effect: &Effect) -> bool {
    use baylee_cards_dsl::PlayerRel;
    match effect {
        Effect::Sequence(effects) => effects.iter().any(refusing_costs_a_permanent),
        Effect::SacrificeChosenByOpponent {
            player: PlayerRel::You,
            ..
        }
        | Effect::SacrificeFilter {
            who: PlayerRel::You,
            ..
        } => true,
        _ => false,
    }
}

/// Whether the seat could produce `cost` right now, floating mana plus what
/// is still untapped.
///
/// An estimate, like [`remaining_sources`] it is built on, and deliberately
/// so: the engine's own offer decides what may actually be tapped, and this
/// is asked at moments — choosing a target, answering a tax — where no offer
/// exists yet.
pub(crate) fn can_pay(view: &PlayerView, cost: &baylee_core::mana::ManaCost) -> bool {
    view.seat(resource_player(view)).is_some_and(|seat| {
        manaplan::plan_frozen(cost, &seat.mana_pool, &remaining_sources(view)).is_some()
    })
}

/// A policy-21 optional token price can be paid with stored charges, once
/// per available activation. No legal offer accompanies the yes/no prompt.
pub(crate) fn can_pay_token_price(
    view: &PlayerView,
    cost: &ManaCost,
    context: &DecisionContext<'_>,
    live_offer: bool,
) -> bool {
    let Some(seat) = view.seat(resource_player(view)) else {
        return false;
    };
    let estimate;
    let offer = if let Some(offer) = context.optional_mana_offer.filter(|_| live_offer) {
        offer
    } else {
        estimate = own_offer(view, ManaEstimate::TokenPrice);
        &estimate
    };
    let mut sources = sources(view, offer);
    crate::spend::repeat_counter_sources_with_limits(view, &mut sources, live_offer);
    manaplan::plan_frozen(cost, &seat.mana_pool, &sources)
        .is_some_and(|plan| plan_survives(view, &plan.steps, 0))
}

/// Only for evaluating a colour response. Actual taps always come from the
/// engine's offer in `sources`, including its timing and conditional checks.
pub(crate) fn remaining_sources(view: &PlayerView) -> Vec<Source> {
    sources(view, &own_offer(view, ManaEstimate::Now))
}

/// [`remaining_sources`], and beside them the restricted taps of the same
/// estimate whose mana may pay for casting `spell` as far as the view can
/// tell ([`HeuristicAgent::admits`], CR 106.6): Vodalian Arcanist's `{C}`
/// for an instant or a sorcery, never Ancient Ziggurat's for one. For a
/// question that carries no offer, where the engine's own statement
/// (`LegalActions::restricted_taps`) is not at hand; a restriction the view
/// cannot read admits nothing.
pub(crate) fn remaining_sources_for(
    view: &PlayerView,
    spell: ObjectId,
) -> (Vec<Source>, Vec<Source>) {
    let estimate = own_offer(view, ManaEstimate::Now);
    let (restricted, plain) = split_restricted(offers(view, &estimate));
    let reader = HeuristicAgent::new(crate::AIProfile::default());
    let restricted = restricted
        .into_iter()
        .filter(|offer| {
            offer.only_for.as_ref().is_some_and(|restriction| {
                reader.admits(view, restriction, Some(offer.source.id), spell)
            })
        })
        .map(|offer| offer.source)
        .collect();
    (usable(view, &estimate, plain), restricted)
}

/// The price `effect` puts off to the next upkeep: what the delayed ability it
/// creates asks for, read off the card's list, where that ability is printed.
fn deferred_price(
    spells: &'static [AbilityDef],
    effect: &Effect,
) -> Option<&'static baylee_core::mana::ManaCost> {
    let Effect::AtNextUpkeepPrinted { ability } = effect else {
        return None;
    };
    let AbilityDef::Triggered { effects, .. } = spells.get(usize::try_from(*ability).ok()?)? else {
        return None;
    };
    effects.iter().find_map(|effect| match effect {
        Effect::PayManaOrLose { cost } => Some(cost),
        _ => None,
    })
}

/// Whether this seat's mana sources, all untapped again, make `cost`: what
/// it can pay in its next upkeep (CR 502.3), with nothing floating.
pub(crate) fn pays_next_turn(view: &PlayerView, cost: &baylee_core::mana::ManaCost) -> bool {
    manaplan::plan_frozen(
        cost,
        &baylee_view::ManaPoolView::default(),
        &sources(view, &own_offer(view, ManaEstimate::NextUntap)),
    )
    .is_some()
}

fn ring_bearer_score(view: &PlayerView, id: ObjectId) -> i64 {
    let Some(o) = view.object(id) else {
        return 0;
    };
    let cant_attack =
        o.keywords & (KeywordSet::DEFENDER.bits() | KeywordSet::CANT_ATTACK.bits()) != 0;
    if cant_attack {
        return -1_000;
    }
    let p = i64::from(o.power.unwrap_or(0));
    let power_tier = match p {
        1 | 2 => 400 + p * 40,
        3 => 320,
        4.. => 220 + p.min(10) * 10,
        _ => 100,
    };
    let ready = if !o.status.contains(baylee_view::ObjectStatus::TAPPED)
        && (!o.summoning_sick || o.keywords & KeywordSet::HASTE.bits() != 0)
    {
        80
    } else {
        0
    };
    let non_legendary = if o
        .supertypes
        .contains(baylee_core::types::SupertypeSet::LEGENDARY)
    {
        0
    } else {
        30
    };
    power_tier + ready + non_legendary
}

/// Caps `max` on `Pending::ChooseTargets` when casting a spell with `Strive`
/// (`AbilityDef::PerExtraTargetCost`, `CR 207.2c`) or `FaceDef::extra_target_cost`
/// so the seat never selects more targets than its mana pool + untapped mana
/// sources can pay for (`CR 601.2f`, `CR 734.2`).
pub(crate) fn strive_target_cap(
    view: &PlayerView,
    min: u32,
    max: u32,
    context: &DecisionContext<'_>,
) -> u32 {
    if max <= 1 || context.second_instance || context.copying.is_some() {
        return max;
    }
    let (Some(spell), Some(printed)) = (context.source, context.printed) else {
        return max;
    };
    let Some(def) = baylee_cards::by_index(printed.card()) else {
        return max;
    };
    let face_idx = usize::from(printed.face());
    let each = def.per_extra_target_cost(face_idx).or_else(|| {
        def.faces
            .get(face_idx)
            .filter(|f| f.extra_target_cost > 0)
            .map(|f| ManaCost::from_symbol_generic(f.extra_target_cost))
    });
    let Some(each) = each else {
        return max;
    };
    let base = context
        .cost
        .unwrap_or_else(|| {
            def.faces
                .get(face_idx)
                .map_or(ManaCost::ZERO, |f| f.mana_cost)
        })
        .with_x(context.x);
    strive_affordable_targets(view, spell, (min, max), &base, &each)
}

pub(crate) fn strive_affordable_targets(
    view: &PlayerView,
    spell: ObjectId,
    (min, max): (u32, u32),
    base: &ManaCost,
    each: &ManaCost,
) -> u32 {
    let Some(seat) = view.seat(resource_player(view)) else {
        return max;
    };
    let (sources, _) = crate::mana_sources_in_view_for(view, spell);
    let mut lo = min.max(1).min(max);
    let mut hi = max.min(50);
    while lo < hi {
        let mid = lo + (hi - lo).div_ceil(2);
        let needed = base.combine_n(each, mid.saturating_sub(1));
        if manaplan::plan_frozen(&needed, &seat.mana_pool, &sources).is_some() {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo.max(min)
}

fn either_cost_pair(
    context: &DecisionContext<'_>,
    index: u8,
) -> Option<(
    &'static baylee_cards_dsl::Cost,
    &'static baylee_cards_dsl::Cost,
)> {
    let printed = context.printed?;
    let def = baylee_cards::by_index(printed.card())?;
    let face_idx = usize::from(printed.face());
    let either_of = |part: &'static CostPart| match part {
        CostPart::Either(a, b) => Some((*a, *b)),
        _ => None,
    };
    if let Some(ab_idx) = context.ability_index
        && let Some(
            ability @ (AbilityDef::Activated { cost, .. }
            | AbilityDef::ActivatedConditional { cost, .. }
            | AbilityDef::ModalActivated { cost, .. }),
        ) = def
            .abilities_for_face(face_idx)
            .get(usize::try_from(ab_idx).ok()?)
    {
        return cost
            .parts
            .iter()
            .filter_map(either_of)
            .nth(usize::from(index))
            .or_else(|| {
                baylee_cards_dsl::cost_or_instead(def.abilities_for_face(face_idx), ability)
                    .filter(|_| index == 0)
            });
    }
    let f = def.faces.get(face_idx)?;
    f.mandatory_additional_costs
        .iter()
        .filter_map(either_of)
        .nth(usize::from(index))
}

impl HeuristicAgent {
    /// Whether the first branch (`YesNo(true)`) of `CostPart::Either(a, b)` is
    /// cheaper to pay than the second branch (`YesNo(false)`).
    pub(crate) fn prefers_first_cost_branch(
        &self,
        view: &PlayerView,
        context: &DecisionContext<'_>,
        index: u8,
    ) -> bool {
        let Some((a, b)) = either_cost_pair(context, index) else {
            return true;
        };
        self.prefers_cost_branch_pair(view, context, a, b)
    }

    pub(crate) fn prefers_cost_branch_pair(
        &self,
        view: &PlayerView,
        context: &DecisionContext<'_>,
        a: &baylee_cards_dsl::Cost,
        b: &baylee_cards_dsl::Cost,
    ) -> bool {
        let id = context.source.unwrap_or_else(|| ObjectId::new(0, 0));
        let origin = crate::worth::Origin {
            id,
            object: view.object(id),
        };
        let branch_mana_ok = |extra: &ManaCost| {
            if *extra == ManaCost::ZERO {
                return true;
            }
            let Some(seat) = view.seat(resource_player(view)) else {
                return false;
            };
            let base = context.cost.unwrap_or(ManaCost::ZERO).with_x(context.x);
            let (sources, _) = crate::mana_sources_in_view_for(view, id);
            manaplan::plan_frozen(&base.combine(extra), &seat.mana_pool, &sources).is_some()
        };
        let wa = branch_mana_ok(&a.mana)
            .then(|| self.cost_worth(view, origin, a))
            .flatten();
        let wb = branch_mana_ok(&b.mana)
            .then(|| self.cost_worth(view, origin, b))
            .flatten();
        match (wa, wb) {
            (Some(ca), Some(cb)) => ca <= cb,
            (Some(_), None) => true,
            (None, Some(_)) => false,
            (None, None) => a.mana.cmc() <= b.mana.cmc(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ManaEstimate {
    /// A snapshot of current taps, frozen for older policies.
    Now,
    /// After untap, with creatures no longer summoning sick.
    NextUntap,
    /// A current price, with counter-paid abilities priced explicitly.
    TokenPrice,
}

/// The mana abilities, as an offer would list them: an estimate off the
/// view, never actions to send.
fn own_offer(view: &PlayerView, mode: ManaEstimate) -> LegalActions {
    let price = mode == ManaEstimate::TokenPrice;
    let mut estimate = LegalActions::default();
    for object in view.battlefield_of(resource_player(view)) {
        if object.status.is_phased_out() {
            continue;
        }
        let can_tap = mode == ManaEstimate::NextUntap
            || !(object.status.contains(baylee_view::ObjectStatus::TAPPED)
                || (object.summoning_sick
                    && object.types.contains(TypeSet::CREATURE)
                    && object.keywords & KeywordSet::HASTE.bits() == 0));
        if !can_tap && !price {
            continue;
        }
        if can_tap
            && manaplan::basic_land_colors(&object.subtypes)
                .next()
                .is_some()
        {
            estimate.mana_abilities.push(object.id);
        }
        // Stable identities are not vector positions. Feed inherited public
        // definitions through the same conservative reader as actual offers;
        // it refuses mana-priced activations instead of inventing free output.
        let slots = object
            .grants
            .iter()
            .filter(|grant| grant.mana_ability)
            .map(|grant| grant.slot)
            .chain(object.granted_mana_options().map(|mana| mana.slot));
        for slot in slots {
            let index = baylee_engine::choice::granted_ability(slot);
            // A real offer certifies a conditional activation. An estimate
            // has no such certification and must not assume its condition.
            match crate::activate::printed(view, object.id, index) {
                Some(AbilityDef::ActivatedConditional { .. }) => continue,
                Some(AbilityDef::Activated { cost, .. }) if price => {
                    if !can_pay_mana_ability_cost(object, cost.parts, can_tap) {
                        continue;
                    }
                }
                _ if !can_tap => continue,
                _ => {}
            }
            let action = (object.id, index);
            if !estimate.abilities.contains(&action) {
                estimate.abilities.push(action);
            }
        }
        // What the object can tap for, which for a copy is what the copied
        // card prints (CR 707.2) — the index is into that list, as the
        // engine's offer is.
        for (index, ability) in crate::activate::printed_list(object).iter().enumerate() {
            // Conditional activations need an offer to certify them. The
            // colour estimate can omit a source but must not rely on one.
            if let AbilityDef::Activated {
                cost,
                mana_ability: true,
                ..
            } = ability
                && (!price || can_pay_mana_ability_cost(object, cost.parts, can_tap))
            {
                estimate
                    .abilities
                    .push((object.id, u32::try_from(index).unwrap_or(u32::MAX)));
            }
        }
    }
    estimate
}

fn can_pay_mana_ability_cost(
    object: &baylee_view::PublicObject,
    parts: &[CostPart],
    can_tap: bool,
) -> bool {
    // Without a fresh tap, only a pure counter price is modeled here.
    (can_tap || matches!(parts, [CostPart::RemoveCounterSelf { .. }]))
        && parts.iter().all(|part| {
            let CostPart::RemoveCounterSelf { kind, .. } = part else {
                return true;
            };
            let owed: u32 = parts
                .iter()
                .filter_map(|part| match part {
                    CostPart::RemoveCounterSelf { kind: other, n } if other == kind => {
                        Some(u32::from(*n))
                    }
                    _ => None,
                })
                .sum();
            u32::from(object.counter_count(crate::worth::counter_view(*kind))) >= owed
        })
}

/// The cards that keep a total the question states (crew's "total power N
/// or greater", CR 702.122a): the heaviest first, by the weights the
/// question counts with, until there are `min` of them and the total is
/// reached, so as few cards as the question allows are spent. `None` where
/// that walk keeps no answer: a total with an upper bound, which nothing in
/// the pool asks.
pub(crate) fn reach_total(
    options: &[ObjectId],
    min: u8,
    max: u8,
    total: &baylee_engine::choice::CardTotal,
) -> Option<Vec<ObjectId>> {
    let (min, max) = (usize::from(min), usize::from(max));
    let mut ranked: Vec<(i32, ObjectId)> = options
        .iter()
        .zip(&total.weights)
        .map(|(id, weight)| (*weight, *id))
        .collect();
    ranked.sort_by_key(|&(weight, id)| (std::cmp::Reverse(weight), id));
    let mut chosen = Vec::new();
    for (_, id) in ranked {
        if chosen.len() >= max || chosen.len() >= min && total.fault(options, &chosen).is_none() {
            break;
        }
        chosen.push(id);
    }
    ((min..=max).contains(&chosen.len()) && total.fault(options, &chosen).is_none())
        .then_some(chosen)
}

impl HeuristicAgent {
    /// Answer `Pending::ChooseNumber` when resolving `Effect::ChooseNumberEx`.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn choose_number_ex_answer(
        &self,
        view: &PlayerView,
        min: u32,
        max: u32,
        context: &DecisionContext<'_>,
    ) -> Option<u32> {
        use baylee_cards_dsl::{Amount, Effect, PlayerRel, VariablePayKind};
        let (pay_cost, then, tail): (Option<VariablePayKind>, &[Effect], &[Effect]) =
            if let Some((Effect::ChooseNumberEx { pay_cost, then, .. }, rest)) =
                context.effects.split_first()
            {
                (*pay_cost, *then, rest)
            } else {
                let top = view.top_of_stack()?;
                let printed = crate::tactics::stack_effects(view, top);
                let mut found = None;
                for slice in printed {
                    for (i, eff) in slice.iter().enumerate() {
                        if let Effect::ChooseNumberEx { pay_cost, then, .. } = eff {
                            found = Some((*pay_cost, *then, &slice[i + 1..]));
                            break;
                        }
                    }
                    if found.is_some() {
                        break;
                    }
                }
                found?
            };

        let me = view.seat;
        let my_life = view.seat(me).map_or(0, |s| s.life);
        let safe_max = if pay_cost == Some(VariablePayKind::Life) {
            u32::try_from((my_life - 5).max(0))
                .unwrap_or(0)
                .clamp(min, max)
        } else {
            max
        };

        // Opponent spell asking us to choose a number (e.g. Choice of Damnations):
        // pick a balanced number preserving a surviving life margin and permanents.
        if let Some(top) = view.top_of_stack()
            && self.hostile(top.controller, me)
            && pay_cost.is_none()
        {
            let perms = u32::try_from(view.battlefield_of(me).count()).unwrap_or(0);
            let life_bound = u32::try_from((my_life - 1).max(0) / 2).unwrap_or(0);
            return Some(perms.max(life_bound).clamp(min, safe_max));
        }

        let followups = then.iter().chain(tail.iter());
        for eff in followups {
            match eff {
                Effect::DealDamage {
                    amount: Amount::ResolutionChosenNumber,
                    ..
                } => {
                    if let Some(target_ref) = view.top_of_stack().and_then(|s| s.targets.first()) {
                        return Some(match target_ref {
                            baylee_view::TargetRef::Object(r) => match view.object(r.object) {
                                Some(o) if !self.hostile(o.controller, me) => min,
                                Some(o) => lethal_units_for(o, safe_max).clamp(min, safe_max),
                                None => safe_max,
                            },
                            baylee_view::TargetRef::Player(p) => {
                                if self.hostile(*p, me) {
                                    safe_max
                                } else {
                                    min
                                }
                            }
                        });
                    }
                }
                Effect::PumpTarget {
                    power, toughness, ..
                } if (power.is_negative() || toughness.is_negative()) => {
                    if let Some(baylee_view::TargetRef::Object(r)) =
                        view.top_of_stack().and_then(|s| s.targets.first())
                        && let Some(o) = view.object(r.object)
                    {
                        if !self.hostile(o.controller, me) {
                            return Some(min);
                        }
                        let left = u32::try_from(o.toughness.unwrap_or(0).max(0)).unwrap_or(0);
                        return Some(left.clamp(min, safe_max));
                    }
                }
                Effect::PlayerMayPayOr {
                    mana: Amount::ResolutionChosenNumber,
                    effect:
                        Effect::CounterTargetSpell
                        | Effect::CounterTargetSpellToExile
                        | Effect::CounterTargetSpellOrAbility,
                    ..
                } => {
                    if let Some(baylee_view::TargetRef::Object(r)) =
                        view.top_of_stack().and_then(|s| s.targets.first())
                        && let Some(spell_obj) = view.stack.iter().find(|s| s.id == r.object)
                    {
                        if !self.hostile(spell_obj.controller, me) {
                            return Some(min);
                        }
                        let opp = spell_obj.controller;
                        let floating = view
                            .seat(opp)
                            .map_or(0, |s| u32::try_from(s.mana_pool.total()).unwrap_or(0));
                        let untapped = u32::try_from(
                            view.battlefield_of(opp)
                                .filter(|p| {
                                    !p.status.is_tapped()
                                        && p.types.contains(baylee_core::types::TypeSet::LAND)
                                })
                                .count(),
                        )
                        .unwrap_or(0);
                        return Some(
                            floating
                                .saturating_add(untapped)
                                .saturating_add(1)
                                .clamp(min, safe_max),
                        );
                    }
                }
                Effect::SacrificeAmountForPlayers {
                    who: PlayerRel::EachPlayer,
                    filter,
                    amount: Amount::ResolutionChosenNumber,
                } => {
                    let matches_board = |o: &baylee_view::PublicObject| {
                        self.filter_matches(
                            filter,
                            view,
                            o,
                            baylee_cards_dsl::ZoneRef::Battlefield,
                            context.source,
                        )
                        .unwrap_or(true)
                    };
                    let mine =
                        u32::try_from(view.battlefield_of(me).filter(|o| matches_board(o)).count())
                            .unwrap_or(0);
                    let opp_max = view
                        .seats
                        .iter()
                        .filter(|s| self.hostile(s.player, me))
                        .map(|s| {
                            u32::try_from(
                                view.battlefield_of(s.player)
                                    .filter(|o| matches_board(o))
                                    .count(),
                            )
                            .unwrap_or(0)
                        })
                        .max()
                        .unwrap_or(0);
                    return Some(if opp_max > mine {
                        opp_max.clamp(min, safe_max)
                    } else {
                        min
                    });
                }
                Effect::DestroyAll { filter, .. }
                    if pay_cost.is_none() && filter_reads_chosen_cmc(filter) =>
                {
                    let mut candidates = std::collections::BTreeSet::new();
                    for o in &view.battlefield {
                        if self.hostile(o.controller, me)
                            && (min..=safe_max).contains(&o.mana_value)
                        {
                            candidates.insert(o.mana_value);
                        }
                    }
                    let mut best: Option<(i64, u32)> = None;
                    for cmc in candidates {
                        let mut net = 0_i64;
                        for o in &view.battlefield {
                            if o.keywords & baylee_cards_dsl::KeywordSet::INDESTRUCTIBLE.bits() != 0
                            {
                                continue;
                            }
                            if self.filter_matches_with_chosen_cmc(
                                filter,
                                view,
                                o,
                                context.source,
                                cmc,
                            ) != Some(true)
                            {
                                continue;
                            }
                            let worth = Self::permanent_worth(view, o);
                            if self.hostile(o.controller, me) {
                                net += worth;
                            } else if o.controller == me
                                || (self.profile.plays(crate::AIProfile::TEAM_PLAY)
                                    && !self.hostile(o.controller, me))
                            {
                                net -= worth;
                            }
                        }
                        if net > 0 && best.is_none_or(|(kept, _)| net > kept) {
                            best = Some((net, cmc));
                        }
                    }
                    return Some(best.map_or(min, |(_, cmc)| cmc));
                }
                _ => {}
            }
        }

        Some(safe_max.clamp(min, max))
    }

    /// Answer `Pending::ChooseCards` for Aura/Equipment relocation (`ChoicePrompt::NewHost`
    /// and `Effect::MoveAttachment`).
    pub(crate) fn move_attachment_answer(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        min: u8,
        max: u8,
        explicit_aura: Option<ObjectId>,
        context: &DecisionContext<'_>,
    ) -> Vec<ObjectId> {
        use baylee_cards_dsl::{Effect, TargetSpec};
        use baylee_core::types::TargetSide;

        let att_obj = explicit_aura.and_then(|id| view.object(id)).or_else(|| {
            if let Some(Effect::MoveAttachment { attachment, .. }) = context.effects.first() {
                match attachment {
                    TargetSpec::ThisObject => context
                        .source
                        .or_else(|| {
                            view.top_of_stack().map(|s| match s.stack_item {
                                Some(baylee_view::StackItem::Ability { source, .. }) => source,
                                _ => s.id,
                            })
                        })
                        .and_then(|id| view.object(id)),
                    _ => view
                        .top_of_stack()
                        .and_then(|s| s.targets.first())
                        .and_then(|t| match t {
                            baylee_view::TargetRef::Object(r) => view.object(r.object),
                            baylee_view::TargetRef::Player(_) => None,
                        }),
                }
            } else {
                None
            }
        });

        let want_hostile = att_obj
            .and_then(|o| baylee_engine::target_side::aura_side(crate::activate::printed_list(o)))
            .is_some_and(|side| side == TargetSide::Harmful);

        let me = view.seat;
        let mut desired: Vec<ObjectId> = options
            .iter()
            .copied()
            .filter(|id| {
                view.object(*id).is_some_and(|o| {
                    let is_hostile = self.hostile(o.controller, me);
                    if want_hostile {
                        is_hostile
                    } else {
                        !is_hostile
                    }
                })
            })
            .collect();

        desired.sort_by_key(|id| {
            (
                std::cmp::Reverse(
                    view.object(*id)
                        .map_or(0, |o| Self::permanent_worth(view, o)),
                ),
                *id,
            )
        });

        if !desired.is_empty() {
            desired.truncate(usize::from(max.max(1)));
            return desired;
        }
        if min == 0 {
            return Vec::new();
        }
        let mut fallback = options.to_vec();
        fallback.sort_by_key(|id| {
            (
                view.object(*id)
                    .map_or(0, |o| Self::permanent_worth(view, o)),
                *id,
            )
        });
        fallback.truncate(usize::from(min));
        fallback
    }

    /// Answer `Pending::ChooseCards` for `Effect::AttachChosen`: select
    /// beneficial attachments for friendly hosts (or harmful Auras for hostile
    /// hosts), declining when `optional` (`min == 0`) and no attachment helps.
    pub(crate) fn attach_chosen_answer(
        &self,
        view: &PlayerView,
        options: &[ObjectId],
        min: u8,
        max: u8,
        context: &DecisionContext<'_>,
    ) -> Vec<ObjectId> {
        use baylee_cards_dsl::{Effect, TargetSpec};
        use baylee_core::types::TargetSide;

        let me = view.seat;
        let host_is_hostile = context
            .effects
            .iter()
            .find_map(|e| match e {
                Effect::AttachChosen { to, .. } => Some(*to),
                _ => None,
            })
            .is_some_and(|to| match to {
                TargetSpec::ThisObject => context
                    .source
                    .and_then(|id| view.object(id))
                    .is_some_and(|o| self.hostile(o.controller, me)),
                _ => view
                    .top_of_stack()
                    .and_then(|s| s.targets.first())
                    .is_some_and(|t| match t {
                        baylee_view::TargetRef::Object(r) => view
                            .object(r.object)
                            .is_some_and(|o| self.hostile(o.controller, me)),
                        baylee_view::TargetRef::Player(p) => self.hostile(*p, me),
                    }),
            });

        let mut desired: Vec<ObjectId> = options
            .iter()
            .copied()
            .filter(|id| {
                let is_harmful = view
                    .object(*id)
                    .and_then(|o| {
                        baylee_engine::target_side::aura_side(crate::activate::printed_list(o))
                    })
                    .is_some_and(|side| side == TargetSide::Harmful);
                is_harmful == host_is_hostile
            })
            .collect();

        desired.sort_by_key(|id| {
            (
                std::cmp::Reverse(
                    view.object(*id)
                        .map_or(0, |o| Self::permanent_worth(view, o)),
                ),
                *id,
            )
        });
        if !desired.is_empty() {
            desired.truncate(usize::from(max));
            return desired;
        }
        if min == 0 {
            return Vec::new();
        }
        let mut fallback = options.to_vec();
        fallback.sort_by_key(|id| {
            (
                view.object(*id)
                    .map_or(0, |o| Self::permanent_worth(view, o)),
                *id,
            )
        });
        fallback.truncate(usize::from(min));
        fallback
    }

    fn filter_matches_with_chosen_cmc(
        &self,
        filter: &Filter,
        view: &PlayerView,
        object: &baylee_view::PublicObject,
        this: Option<ObjectId>,
        chosen: u32,
    ) -> Option<bool> {
        use baylee_cards_dsl::Amount;
        match filter {
            Filter::CmcEqualsAmount(Amount::ResolutionChosenNumber) => {
                Some(object.mana_value == chosen)
            }
            Filter::And(parts) => {
                let mut unknown = false;
                for part in *parts {
                    match self.filter_matches_with_chosen_cmc(part, view, object, this, chosen) {
                        Some(false) => return Some(false),
                        None => unknown = true,
                        Some(true) => {}
                    }
                }
                (!unknown).then_some(true)
            }
            Filter::Or(parts) => {
                let mut unknown = false;
                for part in *parts {
                    match self.filter_matches_with_chosen_cmc(part, view, object, this, chosen) {
                        Some(true) => return Some(true),
                        None => unknown = true,
                        Some(false) => {}
                    }
                }
                (!unknown).then_some(false)
            }
            Filter::Not(inner) => self
                .filter_matches_with_chosen_cmc(inner, view, object, this, chosen)
                .map(|b| !b),
            _ => self.filter_matches(
                filter,
                view,
                object,
                baylee_cards_dsl::ZoneRef::Battlefield,
                this,
            ),
        }
    }
}

fn filter_reads_chosen_cmc(filter: &baylee_cards_dsl::Filter) -> bool {
    use baylee_cards_dsl::{Amount, Filter};
    match filter {
        Filter::CmcEqualsAmount(Amount::ResolutionChosenNumber) => true,
        Filter::And(parts) | Filter::Or(parts) => parts.iter().any(filter_reads_chosen_cmc),
        Filter::Not(inner) | Filter::ControllerControls(inner) => filter_reads_chosen_cmc(inner),
        _ => false,
    }
}

fn lethal_units_for(o: &baylee_view::PublicObject, fallback: u32) -> u32 {
    if let Some(t) = o.toughness {
        let rem = i32::from(t) - i32::from(o.damage);
        return u32::try_from(rem.max(1)).unwrap_or(1);
    }
    if let Some(l) = o.loyalty {
        return u32::from(l.max(1));
    }
    let defense = o.counter_count(baylee_view::CounterKind::Defense);
    if defense > 0 {
        return u32::from(defense);
    }
    fallback
}

#[cfg(test)]
mod tests;
