//! Effect-based choices, shared by targeting, planeswalkers and deck analysis.
//! Unknown effects retain the general policy; new cards need no name table.

use baylee_cards_dsl::{
    AbilityDef, Amount, CounterKind, DivisionAmount, Effect, Filter, KeywordSet, TargetSpec,
};
use baylee_core::ids::{CardIndex, ObjectId, PlayerId, SubtypeId};
use baylee_core::types::TypeSet;
use baylee_engine::choice::PlayerAction;
use baylee_engine::engine::DecisionContext;
use baylee_view::{CounterKind as ViewCounter, PlayerView, PublicObject, RulesFace};

use crate::HeuristicAgent;

#[derive(Clone, Copy, Default)]
pub(crate) struct Meaning {
    pub benefit: i32,
    pub damage: u32,
    pub removal: bool,
    pub destroy: bool,
    pub counter: bool,
    pub draw: u32,
    commander_draws: u32,
    pub value: i64,
    /// A counter kind whose sign is not its own: see [`meaning`]'s
    /// `AddCounter` arm. Scored per candidate object by
    /// [`HeuristicAgent::clock_score`] instead of by `benefit`.
    pub clock: Option<CounterKind>,
    /// A +X/+Y or −X/−Y counter, kept **beside** its `benefit` rather than
    /// instead of it.
    ///
    /// The sign of one of these is its own almost everywhere, so this is not
    /// a second `clock`: the benefit still decides which side of the table
    /// the counter goes to. What it is for is the one card that reads its
    /// own counters back — undying asks whether the creature had a +1/+1
    /// counter on it and persist whether it had a −1/−1 one — where the
    /// helpful counter is the one that switches the return off. That is a
    /// question about the *object*, which `meaning` never sees.
    pub size_counter: Option<CounterKind>,
}

impl Meaning {
    pub(crate) fn draws(self, view: &PlayerView) -> u32 {
        let casts = view
            .seat(view.seat)
            .map_or(0, |s| s.commanders.iter().map(|c| c.casts).sum::<u32>());
        self.draw
            .saturating_add(self.commander_draws.saturating_mul(casts))
    }
}

/// What a target question offers, and how many of it may be named.
#[derive(Clone, Copy)]
pub(crate) struct Offer<'a> {
    pub objects: &'a [ObjectId],
    pub players: &'a [PlayerId],
    pub min: u32,
    pub max: u32,
}

pub(crate) use baylee_engine::target_side::amount;

/// Whether a counter pointed at `o` would take it off the stack.
///
/// The view sets `UNCOUNTERABLE` on a stack object from the predicate the
/// engine's counter asks as it resolves, the printed words and the Cavern of
/// Souls rider alike. Such a spell is a legal target all the same (#243), so
/// the engine offers the counter and it is this seat that must not spend it.
pub(crate) fn counterable(o: &PublicObject) -> bool {
    o.keywords & baylee_cards_dsl::KeywordSet::UNCOUNTERABLE.bits() == 0
}

/// Whether a spell on the stack does nothing but replace itself: every
/// effect draws, scries, surveils or puts cards back, and it nets its caster
/// at most one card. Opt, Serum Visions and Brainstorm do. Ancestral Recall, a
/// tutor, a Mox and a creature spell do not.
///
/// #226: a counter was spent on the first of these the table cast, because
/// every hostile spell was worth the same flat bonus. A counter traded for one
/// is a card for a card its caster was replacing anyway. A positive list on
/// purpose: an effect it does not name makes the spell worth countering,
/// which every spell was before, and so does a spell it cannot read.
pub(crate) fn only_replaces_itself(o: &PublicObject) -> bool {
    let mut effects = printed_effects(o).into_iter().flatten().peekable();
    if effects.peek().is_none() {
        return false;
    }
    let mut net = 0_i64;
    for effect in effects {
        match effect {
            Effect::DrawCards {
                amount: Amount::Fixed(n),
            } => net += i64::from(*n),
            Effect::DrawThenDiscardDrawn {
                draw: Amount::Fixed(n),
                discard,
            } => net += i64::from(n.saturating_sub(u32::from(*discard))),
            Effect::PutFromHandOnTop { count } => net -= i64::from(*count),
            Effect::Scry { .. }
            | Effect::Surveil { .. }
            | Effect::ReorderTopLibrary { .. }
            | Effect::ReorderTopLibraryOf { .. } => {}
            _ => return false,
        }
    }
    net <= 1
}

/// The effects an instant or sorcery on the stack prints, read off its card:
/// the view carries no effect list. Nothing for anything else — an ability
/// on the stack has no types (its base is blank) and names its source's
/// card, and a cycling ability of Opt is not Opt — and nothing for a card
/// this side cannot look up.
pub(crate) fn printed_effects(o: &PublicObject) -> Vec<&'static [Effect]> {
    if !o.types.intersects(TypeSet::INSTANT.union(TypeSet::SORCERY)) {
        return Vec::new();
    }
    let Some(def) = o.card.and_then(|c| baylee_cards::by_index(c.index)) else {
        return Vec::new();
    };
    let face = o.card.map_or(0, |c| usize::from(c.face));
    def.abilities_for_face(face)
        .iter()
        .filter_map(|a| match a {
            AbilityDef::Spell { effects, .. } => Some(*effects),
            _ => None,
        })
        .collect()
}

/// The printed ability a stack object names, if it names one a card or a
/// token prints.
fn stack_ability(view: &PlayerView, o: &PublicObject) -> Option<&'static AbilityDef> {
    let Some(baylee_view::StackItem::Ability {
        token,
        source,
        ability,
        rules,
        ..
    }) = &o.stack_item
    else {
        return None;
    };
    if let Some(tok) = token {
        return usize::try_from(tok.index).ok().and_then(|idx| {
            baylee_cards::tokens::by_token_id(tok.token)?
                .abilities
                .get(idx)
        });
    }
    let ability_ref = (*ability)?;
    usize::try_from(ability_ref.index).ok().and_then(|index| {
        let face = rules.or(o.rules).map_or(0, |r| usize::from(r.face));
        baylee_cards::by_index(ability_ref.card)
            .and_then(|d| {
                d.abilities_for_face(face)
                    .get(index)
                    .or_else(|| d.abilities.get(index))
            })
            .or_else(|| crate::activate::printed(view, *source, ability_ref.index))
    })
}

/// Every effect slice a spell or ability on the stack resolves.
///
/// Instant and sorcery spells carry their printed [`AbilityDef::Spell`]
/// effects; abilities on the stack carry the effects of the activated,
/// triggered or loyalty ability their [`baylee_view::StackItem::Ability`]
/// names.
pub(crate) fn stack_effects(view: &PlayerView, o: &PublicObject) -> Vec<&'static [Effect]> {
    if !matches!(o.stack_item, Some(baylee_view::StackItem::Ability { .. })) {
        return printed_effects(o);
    }
    match stack_ability(view, o) {
        Some(
            AbilityDef::Activated { effects, .. }
            | AbilityDef::ActivatedConditional { effects, .. }
            | AbilityDef::Triggered { effects, .. }
            | AbilityDef::Loyalty { effects, .. },
        ) => vec![*effects],
        Some(
            AbilityDef::ModalActivated { modes, .. } | AbilityDef::ModalTriggered { modes, .. },
        ) => modes.iter().map(|m| m.effects).collect(),
        _ => Vec::new(),
    }
}

/// Whether an ability on the stack asks its own controller for mana as it
/// resolves (CR 605.3a): echo, a pact's price, cumulative upkeep. Echo prints
/// a cost and no effects, so it is read off the ability itself.
pub(crate) fn asks_its_controller_for_mana(view: &PlayerView, o: &PublicObject) -> bool {
    use baylee_cards_dsl::PlayerRel;
    let Some(ability) = stack_ability(view, o) else {
        return false;
    };
    matches!(ability, AbilityDef::Echo { .. })
        || stack_effects(view, o).into_iter().any(|effects| {
            Effect::is_cumulative_upkeep(effects)
                || effects.iter().any(|effect| {
                    matches!(
                        effect,
                        Effect::PayManaOrLose { .. }
                            | Effect::PlayerMayPayOr {
                                player: PlayerRel::You,
                                ..
                            }
                            | Effect::PlayerMayPayManaOr {
                                player: PlayerRel::You,
                                ..
                            }
                    )
                })
        })
}

/// Whether `s` on the stack removes battlefield permanent `o` when it resolves.
pub(crate) fn stack_removes(view: &PlayerView, s: &PublicObject, o: &PublicObject) -> bool {
    let indestructible = o.keywords & KeywordSet::INDESTRUCTIBLE.bits() != 0;
    let creature = o.types.contains(TypeSet::CREATURE);
    stack_effects(view, s).into_iter().any(|effects| {
        let m = meaning(effects, 0);
        if effects.iter().any(crate::policy::removal)
            && !(indestructible && m.destroy && !exiles_or_tucks(effects))
        {
            return true;
        }
        if !creature {
            return false;
        }
        let left = i32::from(o.toughness.unwrap_or(0));
        let delta = toughness_delta(effects, 0);
        let finishes_toughness = delta < 0
            && (left + delta <= 0 || (!indestructible && left - i32::from(o.damage) + delta <= 0));
        let finishes_damage =
            m.damage > 0 && !indestructible && i64::from(m.damage) >= damage_to_finish(o);
        finishes_toughness || finishes_damage
    })
}

fn toughness_delta(effects: &[Effect], x: u32) -> i32 {
    effects
        .iter()
        .map(|effect| match effect {
            Effect::PumpTarget { toughness, .. } | Effect::PumpTargetSlot { toughness, .. } => {
                amount(*toughness, x)
            }
            Effect::AddCounter {
                kind: CounterKind::Minus { toughness, .. },
                amount: count,
            }
            | Effect::PutCountersDivided {
                kind: CounterKind::Minus { toughness, .. },
                amount: count,
            } => -i32::from(*toughness) * amount(*count, x).max(0),
            _ => {
                let (then, otherwise) = effect.branches();
                toughness_delta(then, x).min(toughness_delta(otherwise, x))
            }
        })
        .sum()
}

fn exiles_or_tucks(effects: &[Effect]) -> bool {
    effects.iter().any(|effect| {
        matches!(
            effect,
            Effect::Exile { .. }
                | Effect::ExileTargetsWithCounters { .. }
                | Effect::PutTargetOnBottomOfLibrary
        ) || {
            let (then, otherwise) = effect.branches();
            exiles_or_tucks(then) || exiles_or_tucks(otherwise)
        }
    })
}

/// What a spell or ability on the stack means ([`stack_effects`]), X
/// read as `x`: the view does not say what X a spell was cast with.
pub(crate) fn stack_meaning(view: &PlayerView, o: &PublicObject, x: u32) -> Meaning {
    let mut m = Meaning::default();
    for effects in stack_effects(view, o) {
        m.absorb(meaning(effects, x));
    }
    m
}

/// What a sweep of a target and its namesakes does to the target ("target
/// creature and all other creatures with the same name as that creature get
/// +2/+2"): said of the target alone, whose side decides whom it is for.
fn share_of_the_target(effect: &Effect) -> Option<Effect> {
    let holds_it = |filter: &Filter| match filter {
        Filter::IsRemembered => true,
        Filter::Or(parts) => parts.contains(&Filter::IsRemembered),
        _ => false,
    };
    let target = TargetSpec::Object(&Filter::Any);
    Some(match *effect {
        Effect::DealDamageEach { amount, filter } if holds_it(filter) => {
            Effect::DealDamage { amount, target }
        }
        Effect::PumpFilter {
            filter,
            controlled_by: None,
            power,
            toughness,
            keywords,
            duration,
        } if holds_it(filter) => Effect::PumpTarget {
            power,
            toughness,
            keywords,
            duration,
        },
        Effect::ExileAll { filter, .. } if holds_it(filter) => Effect::exile(target),
        Effect::ReturnAllToHand { filter, .. } if holds_it(filter) => {
            Effect::ReturnToHand { target }
        }
        _ => return None,
    })
}

/// A deliberately partial evaluation vocabulary. Unsupported effects are not
/// mistaken for removal; the coverage ledger records what remains to model.
#[allow(clippy::too_many_lines)] // the partial effect vocabulary stays in one auditable table
pub(crate) fn meaning(effects: &[Effect], x: u32) -> Meaning {
    let mut result = Meaning::default();
    for effect in effects {
        // These instructions bind independent event subjects or grant future
        // abilities; their children do not act once on the current target.
        if baylee_engine::target_side::acts_elsewhere(effect) {
            continue;
        }
        let mut m = Meaning::default();
        // What an effect runs inside itself is [`Effect::branches`]' to say,
        // not this table's. It used to name `Sequence` and `MayDo` and stop
        // there, so removal printed inside a kicker clause or behind "unless
        // you pay" read as no meaning at all — and an effect with no meaning
        // is one `targets` declines to express a preference about.
        let (then, otherwise) = effect.branches();
        if !then.is_empty() || !otherwise.is_empty() {
            m = meaning(then, x);
            m.absorb(meaning(otherwise, x));
        }
        if let Some(benefit) = baylee_engine::target_side::effect_benefit(effect, x) {
            m.benefit = benefit;
        }
        match effect {
            Effect::AddCounter { kind, .. } | Effect::PutCountersDivided { kind, .. } => match kind
            {
                CounterKind::Minus { .. }
                | CounterKind::Poison
                | CounterKind::Rad
                | CounterKind::Stun
                | CounterKind::Finality => {
                    m.size_counter = matches!(kind, CounterKind::Minus { .. }).then_some(*kind);
                }
                CounterKind::Plus { .. }
                | CounterKind::Loyalty
                | CounterKind::Lifelink
                | CounterKind::Deathtouch
                | CounterKind::Flying
                | CounterKind::Indestructible
                | CounterKind::FirstStrike
                | CounterKind::DoubleStrike
                | CounterKind::Haste
                | CounterKind::Hexproof
                | CounterKind::Menace
                | CounterKind::Reach
                | CounterKind::Trample
                | CounterKind::Vigilance
                | CounterKind::Hone
                | CounterKind::Shadow
                | CounterKind::Energy
                | CounterKind::Charge
                | CounterKind::Shield
                | CounterKind::Level => {
                    m.size_counter = matches!(kind, CounterKind::Plus { .. }).then_some(*kind);
                }
                // These two have no sign of their own. A lore counter
                // advances whatever Saga it lands on and a time counter
                // delays whatever is counting down, so both are good for one
                // seat and bad for another depending on the card underneath —
                // which `meaning` cannot see, because it is handed an effect
                // list and no object. Saying 0 here is what made the agent
                // decline to express a preference at all: `targets` bailed on
                // a zero benefit and the fallback aimed at an opponent, which
                // is right for almost every other spell and hands an opponent
                // their next chapter.
                CounterKind::Time | CounterKind::Lore => m.clock = Some(*kind),
                // A custom counter is named by the card that prints it and
                // means whatever that card says; there is no rule to read.
                CounterKind::Bore | CounterKind::Defense | CounterKind::Custom(_) => {}
            },
            Effect::PutCounterChoice { choices, .. } => {
                if m.benefit > 0 {
                    m.size_counter = choices
                        .iter()
                        .copied()
                        .find(|k| matches!(k, CounterKind::Plus { .. }));
                } else if m.benefit < 0 {
                    m.size_counter = choices
                        .iter()
                        .copied()
                        .find(|k| matches!(k, CounterKind::Minus { .. }));
                }
            }
            Effect::PutEachCounterKindFromSource { .. }
            | Effect::PutAllCountersFrom { .. }
            | Effect::PutAllCountersFromIntoFound { .. } => {
                m.size_counter = Some(CounterKind::P1P1);
            }
            Effect::Destroy { .. } | Effect::DestroyTargetSlots { .. } => {
                m.removal = true;
                m.destroy = true;
            }
            Effect::Exile { .. }
            | Effect::ExileTargetsWithCounters { .. }
            | Effect::ReturnToHand { .. }
            | Effect::PutTargetOnBottomOfLibrary
            | Effect::PhaseOutUntilSourceLeaves { .. }
            | Effect::ChangeController { .. }
            | Effect::GainControlEx {
                to: baylee_cards_dsl::PlayerRel::You,
                ..
            } => {
                m.removal = true;
            }
            Effect::CounterTargetSpell
            | Effect::CounterTargetSpellToExile
            | Effect::CounterTargetAbility
            | Effect::CounterTargetSpellOrAbility => {
                m.counter = true;
            }
            Effect::DealDamage { amount: n, .. }
            | Effect::DamagePermanentAndController {
                permanent_amount: n,
                ..
            }
            | Effect::DealDamageExcessToController { amount: n, .. }
            | Effect::GrantorDealsDamage { amount: n, .. }
            | Effect::DealDamageEvenly { amount: n, .. }
            | Effect::DealDamageWithCappedLifeGain { amount: n }
            | Effect::DealDamageWithLimitedLifeGain { amount: n, .. } => {
                m.damage = u32::try_from(amount(*n, x)).unwrap_or(0);
            }
            Effect::DealDamageDivided { amount: n } => {
                m.damage = match n {
                    DivisionAmount::Counted(n) => u32::try_from(amount(**n, x)).unwrap_or(0),
                    announced => announced.total(x).unwrap_or(0),
                };
            }
            Effect::DrawCards { amount: n } | Effect::DrawCardsFor { amount: n, .. } => {
                m.draw = u32::try_from(amount(*n, x)).unwrap_or(0);
                m.commander_draws = u32::from(matches!(n, Amount::XPlusCommanderCasts));
                m.value = i64::from(m.draw) * 400;
            }
            Effect::DrawThenDiscardDrawn { draw, discard } => {
                m.draw = u32::try_from(amount(*draw, x)).unwrap_or(0);
                m.value = i64::from(m.draw.saturating_sub(u32::from(*discard))) * 400;
            }
            Effect::PutFromHandOnTop { count } => m.value = -i64::from(*count) * 250,
            Effect::Scry { .. }
            | Effect::PlayerScries { .. }
            | Effect::ScryFor { .. }
            | Effect::Surveil { .. } => m.value = 140,
            Effect::CreateToken { .. }
            | Effect::CreateTokenN { .. }
            | Effect::CreateTokenModified { .. }
            | Effect::CreateTokenAttacking { .. }
            | Effect::CreateTokenSized { .. }
            | Effect::Amass { .. }
            | Effect::Empower { .. } => {
                m.value = 500;
            }
            // The one-ply estimate cannot assume lethal before the loss.
            Effect::ExtraTurnWithEndStep { effects } if effects.contains(&Effect::LoseGame) => {
                m.value = -10_000;
            }
            Effect::TakeExtraTurn
            | Effect::ExtraTurnWithEndStep { .. }
            | Effect::ExileLibraryAndShuffleHand { .. } => m.value = 10_000,
            Effect::SearchLibrary { .. }
            | Effect::SearchLibraryUpTo { .. }
            | Effect::PlayersSearch { .. }
            | Effect::LookAtTopPick { .. }
            | Effect::LookAtTopPickThenReorder { .. }
            | Effect::RevealTopAndSort { .. }
            | Effect::LookAtTopMayPut { .. } => m.value = 350,
            Effect::GainLife { .. } => m.value = 80,
            Effect::RememberTargetsThen { then } => {
                for share in then.iter().filter_map(share_of_the_target) {
                    m.absorb(meaning(&[share], x));
                }
            }
            _ => {}
        }
        result.absorb(m);
    }
    result
}

impl Meaning {
    /// Fold another reading into this one.
    ///
    /// One method rather than a block per caller, because there are two of
    /// them now: the effect list's accumulator, and the two branches of an
    /// effect that carries both. A merge written twice is a field that gets
    /// added to one of them.
    fn absorb(&mut self, other: Meaning) {
        self.benefit += other.benefit;
        self.damage = self.damage.saturating_add(other.damage);
        self.draw = self.draw.saturating_add(other.draw);
        self.commander_draws = self.commander_draws.saturating_add(other.commander_draws);
        self.value += other.value;
        self.removal |= other.removal;
        self.destroy |= other.destroy;
        self.counter |= other.counter;
        // The first clock wins. A spell that both advances a Saga and delays
        // a suspended card prints two sentences and would need two target
        // choices; one effect list answering one prompt has one.
        self.clock = self.clock.or(other.clock);
        self.size_counter = self.size_counter.or(other.size_counter);
    }
}

/// The damage that finishes a creature (its toughness less what is marked on
/// it) or a planeswalker (its loyalty); a creature planeswalker takes the
/// larger. Never less than 1: a 0-toughness creature is already dying.
pub(crate) fn damage_to_finish(o: &PublicObject) -> i64 {
    let creature = if o.types.contains(TypeSet::CREATURE) {
        i64::from(o.toughness.unwrap_or(0)) - i64::from(o.damage)
    } else {
        0
    };
    let walker = if o.types.contains(TypeSet::PLANESWALKER) {
        i64::from(o.loyalty.unwrap_or(0))
    } else {
        0
    };
    let battle = if o.types.contains(TypeSet::BATTLE) {
        i64::from(o.counter_count(baylee_view::CounterKind::Defense))
    } else {
        0
    };
    creature.max(walker).max(battle).max(1)
}

pub(crate) fn material(o: &PublicObject) -> i64 {
    let keywords = if o.types.contains(TypeSet::CREATURE) {
        let positive = (o.keywords & !KeywordSet::DEFENDER.bits()).count_ones();
        let defender = u32::from(o.keywords & KeywordSet::DEFENDER.bits() != 0);
        (i64::from(positive) - i64::from(defender)) * 60
    } else {
        0
    };
    200 + i64::from(o.mana_value) * 70
        + i64::from(o.power.unwrap_or(0).max(0)) * 110
        + i64::from(o.toughness.unwrap_or(0).max(0)) * 30
        + keywords
        + if o.commander { 200 } else { 0 }
        + if o.types.contains(TypeSet::PLANESWALKER) {
            500
        } else {
            0
        }
}

impl HeuristicAgent {
    /// The card name a Pithing Needle of the agent's names: the opponents'
    /// permanent it would stop that is worth the most.
    ///
    /// The lock spares a mana ability and not a loyalty ability (CR 605.1a),
    /// so a permanent counts when its printed list has a non-mana
    /// `Activated` or `ActivatedConditional`, or a `Loyalty`. The name is read
    /// off the face its abilities are printed on (`rules`), which for a copy
    /// is the copied card's, and that is the name the copy answers to.
    ///
    /// With nothing to stop, the first card of the pool that is none of the
    /// agent's own visible cards: the engine takes any name its pool has,
    /// and this one locks nothing of the agent's.
    pub(crate) fn card_name(&self, view: &PlayerView) -> (CardIndex, u8) {
        let stops = |face: RulesFace| {
            baylee_cards::by_index(face.card).is_some_and(|def| {
                def.abilities_for_face(usize::from(face.face))
                    .iter()
                    .any(|ability| match ability {
                        AbilityDef::Activated { .. }
                        | AbilityDef::ActivatedConditional { .. }
                        | AbilityDef::ModalActivated { .. } => !ability.is_mana_ability(),
                        AbilityDef::Loyalty { .. } => true,
                        _ => false,
                    })
            })
        };
        let named = |o: &PublicObject| o.rules.or_else(|| o.card.map(RulesFace::from));
        if let Some(face) = view
            .battlefield
            .iter()
            .filter(|o| self.hostile(o.controller, view.seat))
            .filter_map(|o| {
                named(o)
                    .filter(|face| stops(*face))
                    .map(|face| (material(o), face))
            })
            .max_by_key(|(worth, _)| *worth)
            .map(|(_, face)| face)
        {
            return (face.card, face.face);
        }
        let own: Vec<CardIndex> = view
            .hand
            .iter()
            .map(|c| c.card.index)
            .chain(
                view.battlefield_of(view.seat)
                    .filter_map(named)
                    .map(|face| face.card),
            )
            .collect();
        baylee_cards::all()
            .map(|def| def.index)
            .find(|card| !own.contains(card))
            .map_or((CardIndex::new(0), 0), |card| (card, 0))
    }

    pub(crate) fn subtype(&self, view: &PlayerView, options: &[SubtypeId]) -> SubtypeId {
        options
            .iter()
            .copied()
            .max_by_key(|subtype| {
                let hand = view
                    .hand
                    .iter()
                    .filter_map(|c| crate::policy::face(c.card))
                    .filter(|f| f.types.contains(TypeSet::CREATURE) && f.subtypes.contains(subtype))
                    .count();
                let board = view
                    .battlefield_of(view.seat)
                    .filter(|o| {
                        o.types.contains(TypeSet::CREATURE) && o.subtypes.contains(*subtype)
                    })
                    .count();
                let commanders = view
                    .command
                    .iter()
                    .flatten()
                    .filter(|o| {
                        o.controller == view.seat
                            && o.types.contains(TypeSet::CREATURE)
                            && o.subtypes.contains(*subtype)
                    })
                    .count();
                (
                    hand * 3
                        + board * 2
                        + commanders * 4
                        + usize::from(self.strategy.tribe == Some(*subtype)) * 2,
                    std::cmp::Reverse(*subtype),
                )
            })
            .unwrap_or(options[0])
    }

    /// What targeting this permanent costs on top of the spell, because it
    /// has ward (CR 702.21).
    ///
    /// Ward triggers on a spell an **opponent** controls, so it is only ever
    /// asked of a candidate on the other side of the table, and it is asked
    /// here rather than left to the tax question because by then the spell is
    /// already on the stack: a target chosen into a ward the seat cannot pay
    /// is the whole card, and choosing the other creature costs nothing.
    ///
    /// The two answers are a toll and a refusal. A payable ward is priced —
    /// `mana` against the material scale, so a bigger threat is still worth
    /// the tax and an equal one is not — while an unpayable ward sinks the
    /// candidate below everything on offer without sending it past the band
    /// that holds a wrong-side target, because aiming removal at the agent's
    /// own creature to dodge a ward is not an improvement.
    ///
    /// Both halves of the price are read together: CR 601.2 chooses targets
    /// before mana is paid, so the seat has to cover the spell **and** the
    /// tax out of what is untapped now, and `DecisionContext` carries the
    /// spell's own cost at exactly this moment.
    fn ward_priced(
        view: &PlayerView,
        object: &PublicObject,
        context: &DecisionContext<'_>,
        score: i64,
    ) -> i64 {
        // `rules`, because a copy of a warded creature has the ward it
        // copied (CR 707.2) and the card underneath may print none.
        let ward = object
            .rules
            .and_then(|r| baylee_cards::by_index(r.card))
            .and_then(|def| {
                def.abilities
                    .iter()
                    .chain(def.faces.iter().flat_map(|face| face.abilities.iter()))
                    .find_map(|ability| match ability {
                        AbilityDef::Ward { mana } => Some(*mana),
                        _ => None,
                    })
            });
        let Some(mana) = ward else {
            return score;
        };
        let whole = context
            .cost
            .unwrap_or(baylee_core::mana::ManaCost::ZERO)
            .with_more_generic(u32::from(mana));
        if crate::policy::can_pay(view, &whole) {
            score - i64::from(mana) * 60
        } else {
            // A floor rather than a penalty: every untaxed candidate
            // outranks this one, and it still outranks the -10_000 band a
            // wrong-side target sits in.
            -5_000
        }
    }

    /// Whether a counter of this kind on this permanent switches off a return
    /// the permanent would otherwise get.
    ///
    /// Undying asks whether the creature had a +1/+1 counter on it (CR 702.93a)
    /// and persist whether it had a −1/−1 one (CR 702.79a), each checked as the
    /// creature dies. So the counter that helps everywhere else is, on exactly
    /// this creature, the one that costs it a whole body — and it reads the
    /// other way round at the same time: an opponent's undying creature is the
    /// best place in the game for a +1/+1 counter.
    ///
    /// The exact pair and not the family. CR 122.1a makes `+1/+1` a counter
    /// kind of its own, so a +2/+2 counter is not one the keyword counts, and a
    /// rule written over `Plus { .. }` would deny a return that is not in
    /// danger. The keywords are read off the view's projected bits rather than
    /// the card, because a granted undying is undying.
    fn denies_a_return(o: &PublicObject, kind: CounterKind) -> bool {
        let has = |k: baylee_cards_dsl::KeywordSet| o.keywords & k.bits() != 0;
        match kind {
            CounterKind::P1P1 => has(baylee_cards_dsl::KeywordSet::UNDYING),
            CounterKind::M1M1 => has(baylee_cards_dsl::KeywordSet::PERSIST),
            _ => false,
        }
    }
    /// What a counter with no sign of its own is worth on one candidate.
    ///
    /// The sign comes off the card the counter lands on, read as the card its
    /// abilities are printed on (`rules`), which for a copy is the copied
    /// one (CR 707.2). A lore counter advances the
    /// Saga it lands on, which is what that Saga's controller wants; a time
    /// counter is one more upkeep before a suspended card casts itself for
    /// nothing, which is what its owner does not. Positive means "aim here",
    /// and the scale is the one the ranking beside it uses: the count is
    /// taken while the score is above zero, so a negative score is a
    /// candidate the agent names only because the spell requires a target.
    ///
    /// Two shapes are refused rather than guessed, and both are scored 0.
    /// A lore counter that would reach the Saga's final chapter is that
    /// chapter *and* the Saga's death in one — the controller gets the last
    /// ability and loses the permanent, and which of those is worth more is
    /// not a judgment this table can make. And vanishing, the other user of
    /// time counters, runs the opposite way from suspend: a counter added
    /// there buys the permanent another turn. Generated cards (e.g.
    /// `Lavacore Elemental`, `Soultether Golem`) now add time counters only to
    /// themselves without targeting, so targeted `clock_score` still returns 0.
    fn clock_score(&self, view: &PlayerView, object: &PublicObject, kind: CounterKind) -> i64 {
        let friendly = !self.hostile(object.controller, view.seat);
        let def = object.rules.and_then(|r| baylee_cards::by_index(r.card));
        let mut abilities = def.into_iter().flat_map(|d| {
            d.abilities
                .iter()
                .chain(d.faces.iter().flat_map(|face| face.abilities.iter()))
        });
        let on_it = |want: ViewCounter| {
            object
                .counters
                .iter()
                .find(|c| c.kind == want)
                .map_or(0, |c| c.count)
        };
        match kind {
            CounterKind::Lore => {
                let last = abilities
                    .filter_map(|a| {
                        let m = a.max_saga_chapter();
                        (m > 0).then(|| u16::from(m))
                    })
                    .max();
                match last {
                    // Not a Saga at all: a lore counter on it is a sentence
                    // no rule in this pool finishes.
                    None => 0,
                    Some(last) if on_it(ViewCounter::Lore).saturating_add(1) >= last => 0,
                    Some(_) if friendly => 800,
                    Some(_) => -800,
                }
            }
            CounterKind::Time => {
                let suspended = abilities.any(|a| matches!(a, AbilityDef::Suspend { .. }));
                let left = on_it(ViewCounter::Time);
                if !suspended || left == 0 {
                    return 0;
                }
                if friendly {
                    // Delaying my own free spell is never the play.
                    -800
                } else {
                    // Every candidate here is hostile, so what ranks them is
                    // how soon the card would otherwise cast itself: one
                    // counter left is one upkeep away, four is four.
                    1000 - 100 * i64::from(left.min(9))
                }
            }
            _ => 0,
        }
    }

    /// What of this seat's a stack object is aimed at, as a counter's worth
    /// beside the object's own (#226): Path to Exile on my creature is worth
    /// that creature, and not only its own mana value. An opponent's
    /// permanent, or an opponent, adds nothing.
    pub(crate) fn aimed_at_this_seat(&self, view: &PlayerView, o: &PublicObject) -> i64 {
        o.targets
            .iter()
            .map(|t| match t {
                baylee_view::TargetRef::Object(source) => view
                    .target_object(*source)
                    .filter(|target| target.is_current)
                    .and_then(|target| view.object(target.source.object))
                    .filter(|t| !self.hostile(t.controller, view.seat))
                    .map_or(0, material),
                baylee_view::TargetRef::Player(p) => {
                    if self.hostile(*p, view.seat) {
                        0
                    } else {
                        300
                    }
                }
            })
            .sum()
    }

    #[allow(clippy::too_many_arguments)] // the engine's target offer, plus its explanation
    pub(crate) fn targets(
        &self,
        view: &PlayerView,
        objects: &[ObjectId],
        players: &[PlayerId],
        min: u32,
        max: u32,
        context: &DecisionContext<'_>,
    ) -> Option<PlayerAction> {
        // A clone's choice is not answered by a sign either: the copy is
        // this seat's whoever controls the original — see `copying`.
        if let Some(action) = crate::copying::copy_target(view, objects, context) {
            return Some(action);
        }
        let offer = Offer {
            objects,
            players,
            min,
            max,
        };
        // What an opponent's ability is given by this seat's choice.
        if let Some(action) = self.chosen_for_another(view, offer, context) {
            return Some(action);
        }
        // A fight's two questions are answered by what the fight would do,
        // and never by the spell's overall sign — see `fight`.
        if let Some(action) = self.fight_targets(view, objects, min, max, context) {
            return Some(action);
        }
        // This seat's own Aura goes where its statics help this seat's side
        // (`sides`, from generation 11).
        if let Some(action) = self.aura_target(view, objects, players, min, context) {
            return Some(action);
        }
        // Who exchanges life totals is one choice of two players.
        if let Some(action) = self.life_exchange_targets(view, offer, context) {
            return Some(action);
        }
        // A divided prevention goes to those it saves, each its share.
        if let Some(action) = self.divided_prevention_targets(view, offer, context) {
            return Some(action);
        }
        // Two permanents that change controllers are one choice as well.
        if let Some(action) = self.control_exchange_target(view, offer, context) {
            return Some(action);
        }
        // A redirect's and a copy's questions are answered by the spell they
        // turn or copy, and never by their own effect — see `redirect`.
        if let Some(action) = self.stack_targets(view, offer, context) {
            return Some(action);
        }
        // An activation's target is the one it was taken for: the question
        // is answered by the measure `activate::choose` valued it with.
        if let Some(action) = self.ability_targets(view, offer, context) {
            return Some(action);
        }
        // A combat trick goes to the creature whose exchange it turns.
        if let Some(action) = self.trick_answer(view, objects, (min, max), context) {
            return Some(action);
        }
        // A flicker is worth what the flicker does to the one it names —
        // its entering again, its counters lost (CR 400.7), its owner taking
        // it home — and not what the creature is worth: ranked by size it
        // exiled a Soulherder grown on its own triggers over a bare token
        // beside it (#07). Only the ones worth more than nothing are named
        // where the count lets it be none ("you may exile another target").
        if players.is_empty()
            && let Some(action) = self.blink_or_provoke_targets(view, objects, (min, max), context)
        {
            return Some(action);
        }
        // A same-name removal spell can destroy our own copies as well.
        // Rank its whole exchange, not just the permanent named as target.
        if context
            .effects
            .iter()
            .any(|e| matches!(e, Effect::DestroyOthersNamedLike { .. }))
            && let Some(source) = context.source
            && let Some((_, id)) = objects
                .iter()
                .filter_map(|&id| {
                    self.effects_worth(
                        view,
                        crate::worth::Origin::of(view, source),
                        context.effects,
                        crate::worth::Aim::Object(id),
                        context.x,
                    )
                    .map(|worth| (worth, id))
                })
                .max_by_key(|&(worth, id)| (worth, std::cmp::Reverse(id)))
        {
            return Some(PlayerAction::ChooseTargets {
                objects: vec![id],
                players: vec![],
            });
        }
        let divided = Effect::announced_division(context.effects, context.kicked);
        if let Some(total) = divided.and_then(|e| match e {
            Effect::DealDamageDivided { amount } => Some(match amount {
                // Any number of targets, and never more than there is
                // damage: where the view cannot count it, the number offered
                // is the least it can be.
                DivisionAmount::Counted(amount) => self
                    .counted_damage(view, **amount, context)
                    .map_or(offer.max, |n| n.max(offer.max)),
                announced => announced.total(context.x).unwrap_or(offer.max),
            }),
            _ => None,
        }) {
            return Some(self.divided_targets(view, offer, total));
        }
        if let Some(action) = self.divided_counter_targets(view, offer, context) {
            return Some(action);
        }
        self.rank(view, offer, context, self.sided_meaning(context), &[])
    }

    /// A counted total of divided damage, where the view shows it.
    fn counted_damage(
        &self,
        view: &PlayerView,
        amount: Amount,
        context: &DecisionContext<'_>,
    ) -> Option<u32> {
        let origin = crate::worth::Origin::of(view, context.source?);
        if let Amount::CountersOnSource(kind) = amount {
            let kind = crate::worth::counter_view(kind);
            let counters = origin.object?.counters.iter();
            return Some(
                counters
                    .filter(|c| c.kind == kind)
                    .map(|c| u32::from(c.count))
                    .sum(),
            );
        }
        let n = self.count(view, origin, amount, crate::worth::Aim::Nothing, context.x)?;
        u32::try_from(n).ok()
    }

    fn divided_counter_targets(
        &self,
        view: &PlayerView,
        offer: Offer<'_>,
        context: &DecisionContext<'_>,
    ) -> Option<PlayerAction> {
        let Some(Effect::PutCountersDivided {
            kind,
            amount: count_expr,
        }) = Effect::announced_division(context.effects, context.kicked).copied()
        else {
            return None;
        };
        match kind {
            CounterKind::Minus { toughness, .. } if toughness > 0 => {
                let raw = u32::try_from(amount(count_expr, context.x).max(0)).unwrap_or(0);
                let total = if raw > 0 { raw } else { offer.max.min(8) };
                let unit = i64::from(toughness);
                let mut hostile: Vec<&PublicObject> = offer
                    .objects
                    .iter()
                    .filter_map(|id| view.object(*id))
                    .filter(|o| self.hostile(o.controller, view.seat) && !self.answered(view, o))
                    .collect();
                hostile.sort_by_key(|o| (std::cmp::Reverse(material(o)), o.id));
                let mut left = i64::from(total);
                let mut chosen: Vec<ObjectId> = Vec::new();
                let cap = usize::try_from(offer.max).unwrap_or(usize::MAX);
                for o in &hostile {
                    let t = i64::from(o.toughness.unwrap_or(0));
                    let need = if t <= 0 { 1 } else { (t + unit - 1) / unit };
                    if chosen.len() < cap && need <= left {
                        chosen.push(o.id);
                        left -= need;
                    }
                }
                if chosen.is_empty()
                    && offer.max > 0
                    && let Some(o) = hostile.first()
                {
                    chosen.push(o.id);
                }
                for id in offer.objects {
                    if chosen.len() >= usize::try_from(offer.min).unwrap_or(usize::MAX) {
                        break;
                    }
                    if !chosen.contains(id) {
                        chosen.push(*id);
                    }
                }
                Some(PlayerAction::ChooseTargets {
                    objects: chosen,
                    players: Vec::new(),
                })
            }
            CounterKind::Plus { .. }
            | CounterKind::Loyalty
            | CounterKind::Charge
            | CounterKind::Level
            | CounterKind::Energy => {
                let capped = Offer {
                    max: offer.min.max(1).min(offer.max),
                    ..offer
                };
                self.rank(view, capped, context, self.sided_meaning(context), &[])
            }
            _ => None,
        }
    }

    /// The targets for damage divided as this seat chooses (CR 601.2d): the
    /// opponents' creatures and planeswalkers it can finish, most valuable
    /// first, while the damage lasts — a target it cannot finish would only
    /// take a share from one it can. Failing that, the single most valuable
    /// opponent's permanent, which takes it all. Never one of this seat's
    /// own unless the count demands it.
    fn divided_targets(&self, view: &PlayerView, offer: Offer<'_>, total: u32) -> PlayerAction {
        let Offer {
            objects,
            players,
            min,
            max,
        } = offer;
        let mut hostile: Vec<&PublicObject> = objects
            .iter()
            .filter_map(|id| view.object(*id))
            .filter(|o| self.hostile(o.controller, view.seat) && !self.answered(view, o))
            .collect();
        hostile.sort_by_key(|o| (std::cmp::Reverse(material(o)), o.id));
        let mut left = i64::from(total);
        let mut chosen: Vec<ObjectId> = Vec::new();
        for o in &hostile {
            let need = damage_to_finish(o);
            if chosen.len() < usize::try_from(max).unwrap_or(usize::MAX) && need <= left {
                chosen.push(o.id);
                left -= need;
            }
        }
        // Nothing it can finish: the whole of it to an opponent where one
        // may be named, and otherwise to the best creature alone. Before
        // [`AIProfile::WHOLE_BURN`] the creature was named and the opponent
        // beside it, and the damage split between a creature that lived
        // and a player.
        let whole = self
            .profile
            .plays(baylee_core::preset::AIProfile::WHOLE_BURN);
        let face = players.iter().any(|p| self.hostile(*p, view.seat));
        if chosen.is_empty()
            && max > 0
            && !(whole && face)
            && let Some(o) = hostile.first()
        {
            chosen.push(o.id);
            if whole {
                left = 0;
            }
        }
        let mut chosen_players = Vec::new();
        if left > 0
            && chosen.len() < usize::try_from(max).unwrap_or(usize::MAX)
            && let Some(player) = players.iter().find(|p| self.hostile(**p, view.seat))
        {
            chosen_players.push(*player);
        }
        for id in objects {
            if chosen.len() + chosen_players.len() >= usize::try_from(min).unwrap_or(usize::MAX) {
                break;
            }
            if !chosen.contains(id) {
                chosen.push(*id);
            }
        }
        for player in players {
            if chosen.len() + chosen_players.len() >= usize::try_from(min).unwrap_or(usize::MAX) {
                break;
            }
            if !chosen_players.contains(player) {
                chosen_players.push(*player);
            }
        }
        PlayerAction::ChooseTargets {
            objects: chosen,
            players: chosen_players,
        }
    }

    fn blink_or_provoke_targets(
        &self,
        view: &PlayerView,
        objects: &[ObjectId],
        (min, max): (u32, u32),
        context: &DecisionContext<'_>,
    ) -> Option<PlayerAction> {
        let source = context.source?;
        let unwrapped_effects = match crate::optional::may_branch(context.effects) {
            Some(Ok(inner)) => inner,
            _ => context.effects,
        };
        let is_blink = context.effects.iter().any(|e| {
            matches!(
                e,
                Effect::Blink { .. }
                    | Effect::ExileAndReturnAtEndStep
                    | Effect::MoveAndModify { blink: true, .. }
            )
        });
        let is_provoke = unwrapped_effects.iter().any(|e| {
            matches!(
                e,
                Effect::MustBlockSourceIfAbleThisCombat
                    | Effect::MustBlockIfAble {
                        attacker: baylee_cards_dsl::TargetSpec::ThisObject,
                        ..
                    }
            )
        });
        if !is_blink && !is_provoke {
            return None;
        }
        let eval_effects = if is_provoke {
            unwrapped_effects
        } else {
            context.effects
        };
        let mut scored: Vec<(i64, ObjectId)> = objects
            .iter()
            .filter_map(|&id| {
                self.effects_worth(
                    view,
                    crate::worth::Origin::of(view, source),
                    eval_effects,
                    crate::worth::Aim::Object(id),
                    context.x,
                )
                .map(|worth| (worth, id))
            })
            .collect();
        if scored.len() != objects.len() {
            return None;
        }
        scored.sort_by_key(|&(worth, id)| (std::cmp::Reverse(worth), id));
        let take = scored
            .iter()
            .take_while(|(worth, _)| *worth > 0)
            .count()
            .max(usize::try_from(min).unwrap_or(usize::MAX))
            .min(usize::try_from(max).unwrap_or(usize::MAX));
        Some(PlayerAction::ChooseTargets {
            objects: scored.into_iter().take(take).map(|(_, id)| id).collect(),
            players: vec![],
        })
    }

    /// Names the best of `offer` for an effect that means `m`, or `None`
    /// when `m` has no side to prefer. A candidate in `spent` is already on
    /// its way out and scores nothing, unless `m` is a gift: two Paths at one
    /// creature exile it once.
    pub(crate) fn rank(
        &self,
        view: &PlayerView,
        offer: Offer<'_>,
        context: &DecisionContext<'_>,
        m: Meaning,
        spent: &[ObjectId],
    ) -> Option<PlayerAction> {
        let Offer {
            objects,
            players,
            min,
            max,
        } = offer;
        if m.benefit == 0 && m.damage == 0 && m.clock.is_none() {
            return None;
        }
        let beneficial = m.benefit > 0;
        let mut ranked: Vec<(i64, Option<ObjectId>, Option<PlayerId>)> = objects
            .iter()
            .map(|id| {
                let value = view.object(*id).map_or(0, |o| {
                    if let Some(kind) = m.clock {
                        return self.clock_score(view, o, kind);
                    }
                    let friendly = !self.hostile(o.controller, view.seat);
                    let mut score = material(o);
                    // The one counter whose side of the table is decided by
                    // the card under it rather than by its own sign: a +1/+1
                    // counter is the last thing my undying creature wants and
                    // the first thing an opponent's should get. Answered here
                    // and not through `clock`, because the sign is still
                    // right everywhere else — this is a per-object exception
                    // to a rule that holds, not a kind with no rule.
                    if let Some(kind) = m.size_counter
                        && Self::denies_a_return(o, kind)
                    {
                        return if friendly {
                            -score - 10_000
                        } else {
                            Self::ward_priced(view, o, context, score + 500)
                        };
                    }
                    if m.destroy
                        && o.keywords & baylee_cards_dsl::KeywordSet::INDESTRUCTIBLE.bits() != 0
                    {
                        score = 0;
                    }
                    if m.counter {
                        score += self.aimed_at_this_seat(view, o);
                        if !counterable(o) || only_replaces_itself(o) {
                            score = 0;
                        }
                    }
                    if m.damage > 0
                        && i64::from(m.damage)
                            < i64::from(o.toughness.unwrap_or(0)) - i64::from(o.damage)
                    {
                        score /= 8;
                    }
                    if friendly != beneficial {
                        return -score - 10_000;
                    }
                    if !beneficial && (spent.contains(id) || self.answered(view, o)) {
                        return 0;
                    }
                    if friendly {
                        // Ward is an opponent's toll (CR 702.21) and never
                        // this seat's own.
                        return score;
                    }
                    Self::ward_priced(view, o, context, score)
                });
                (value, Some(*id), None)
            })
            .collect();
        ranked.extend(players.iter().map(|p| {
            let friendly = !self.hostile(*p, view.seat);
            let value = if friendly != beneficial {
                -20_000
            } else if m.damage > 0
                && view
                    .seat(*p)
                    .is_some_and(|s| i64::from(s.life) <= i64::from(m.damage))
            {
                1_000_000
            } else {
                100 + i64::from(m.damage) * 30
            };
            (value, None, Some(*p))
        }));
        ranked.sort_by_key(|&(value, object, player)| (std::cmp::Reverse(value), object, player));
        let count = ranked
            .iter()
            .take_while(|(score, _, _)| *score > 0)
            .count()
            .max(usize::try_from(min).unwrap_or(usize::MAX))
            .min(usize::try_from(max).unwrap_or(usize::MAX));
        let mut selected = Vec::new();
        let mut seats = Vec::new();
        for (_, object, player) in ranked.into_iter().take(count) {
            if let Some(o) = object {
                selected.push(o);
            }
            if let Some(p) = player {
                seats.push(p);
            }
        }
        Some(PlayerAction::ChooseTargets {
            objects: selected,
            players: seats,
        })
    }

    pub(crate) fn player_target(
        &self,
        view: &PlayerView,
        options: &[PlayerId],
        context: &DecisionContext<'_>,
    ) -> PlayerId {
        let m = self.sided_meaning(context);
        options
            .iter()
            .copied()
            .rev()
            .max_by_key(|&p| {
                let enemy = self.hostile(p, view.seat);
                if m.draws(view) > 0 {
                    if enemy
                        && view
                            .seat(p)
                            .is_some_and(|s| m.draws(view) > s.library_count)
                    {
                        return 1_000_000;
                    }
                    if !enemy
                        && view
                            .seat(p)
                            .is_some_and(|s| m.draws(view) >= s.library_count)
                    {
                        return -1_000_000;
                    }
                }
                if m.benefit > 0 {
                    if p == view.seat {
                        200
                    } else if enemy {
                        -100
                    } else {
                        100
                    }
                } else if enemy {
                    100
                } else {
                    0
                }
            })
            .unwrap_or(options[0])
    }

    pub(crate) fn effect_value(&self, view: &PlayerView, effects: &[Effect]) -> i64 {
        self.meaning_value(view, meaning(effects, 1))
    }

    /// What an effect that means `m` is worth to this seat on this board.
    pub(crate) fn meaning_value(&self, view: &PlayerView, m: Meaning) -> i64 {
        if m.draw > 0
            && view
                .seat(view.seat)
                .is_some_and(|s| s.library_count <= m.draw)
        {
            return -100_000;
        }
        let target = if m.removal || m.damage > 0 {
            view.battlefield
                .iter()
                .filter(|o| {
                    self.hostile(o.controller, view.seat) && !o.types.contains(TypeSet::LAND)
                })
                .filter(|o| {
                    !m.destroy
                        || o.keywords & baylee_cards_dsl::KeywordSet::INDESTRUCTIBLE.bits() == 0
                })
                .map(material)
                .max()
                .unwrap_or(-200)
        } else if m.benefit > 0 {
            200
        } else {
            0
        };
        m.value + target
    }
}

#[cfg(test)]
mod tests {
    use super::{amount, meaning};
    use baylee_cards_dsl::{Amount, CounterKind, Duration, Effect, KeywordSet, TargetSpec};

    /// `Effect::branches` is asked of every effect before the table below is,
    /// so **removal printed inside a clause is still removal**.
    ///
    /// The table used to name `Sequence` and `MayDo` and stop there, and a
    /// destroy behind "when this is kicked" or "unless you pay" read as no
    /// meaning at all — which is not merely an undervaluation: an effect with
    /// no meaning is one `targets` declines to express a preference about, so
    /// the agent aimed the removal at whatever the fallback picked.
    ///
    /// Both branches are read, because an `IfKicked` is one prompt with two
    /// possible answers and the agent chooses its target before it knows
    /// which.
    #[test]
    fn removal_printed_inside_a_clause_is_still_removal() {
        static DESTROY: [Effect; 1] = [Effect::destroy(TargetSpec::Object(
            &baylee_cards_dsl::Filter::CREATURE,
        ))];
        static MAY: [Effect; 1] = [Effect::MayDo { effects: &DESTROY }];
        static KICKED: [Effect; 1] = [Effect::IfKicked {
            then: &DESTROY,
            otherwise: &[],
        }];
        static OTHERWISE: [Effect; 1] = [Effect::IfKicked {
            then: &[],
            otherwise: &DESTROY,
        }];

        for (what, effects) in [
            ("printed plainly", &DESTROY),
            ("behind a may", &MAY),
            ("behind a kicker", &KICKED),
            ("in the other branch of one", &OTHERWISE),
        ] {
            let m = meaning(effects, 0);
            assert!(m.removal && m.destroy, "removal {what} is removal");
            assert_eq!(m.benefit, -1, "and it is bad for whoever it points at");
        }

        assert!(
            !meaning(&[Effect::MayDo { effects: &[] }], 0).removal,
            "a clause with nothing in it is not removal"
        );
    }

    /// **Two counters have no sign of their own**, and saying nought about
    /// them is not the neutral answer it looks like.
    ///
    /// A lore counter advances whatever Saga it lands on and a time counter
    /// delays whatever is counting down, so each is good for one seat and bad
    /// for another — which `meaning` cannot know, because it is handed an
    /// effect list and no object. A benefit of nought made `targets` decline
    /// to express a preference, and the fallback aimed at an opponent, which
    /// is right for almost every other spell and hands that opponent their
    /// next chapter. So they come back as a `clock` for somebody else to
    /// price, and every other counter keeps a sign.
    #[test]
    fn the_two_counters_with_no_sign_come_back_as_a_clock_instead() {
        let put = |kind| {
            meaning(
                &[Effect::AddCounter {
                    kind,
                    amount: Amount::Fixed(1),
                }],
                0,
            )
        };

        for kind in [CounterKind::Lore, CounterKind::Time] {
            let m = put(kind);
            assert_eq!(m.clock, Some(kind), "{kind:?} is priced per object");
            assert_eq!(m.benefit, 0, "and carries no sign of its own");
        }

        for kind in [
            CounterKind::P1P1,
            CounterKind::Loyalty,
            CounterKind::Lifelink,
            CounterKind::Energy,
            CounterKind::Charge,
            CounterKind::Level,
        ] {
            let m = put(kind);
            assert_eq!(m.benefit, 1, "{kind:?} is a gift");
            assert!(m.clock.is_none(), "{kind:?} needs no second opinion");
        }

        for kind in [
            CounterKind::Minus {
                power: 1,
                toughness: 1,
            },
            CounterKind::Poison,
            CounterKind::Rad,
        ] {
            assert_eq!(put(kind).benefit, -1, "{kind:?} is a penalty");
        }

        let custom = put(CounterKind::Custom(1));
        assert_eq!(
            (custom.benefit, custom.clock),
            (0, None),
            "a custom counter means whatever the card that prints it says, \
             and there is no rule here to read"
        );
    }

    /// **The first clock wins.** A spell that both advances a Saga and delays
    /// a suspended card prints two sentences and would need two target
    /// choices; one effect list answering one prompt has one.
    #[test]
    fn an_effect_list_carries_one_clock_and_it_is_the_first() {
        static BOTH: [Effect; 2] = [
            Effect::AddCounter {
                kind: CounterKind::Lore,
                amount: Amount::Fixed(1),
            },
            Effect::AddCounter {
                kind: CounterKind::Time,
                amount: Amount::Fixed(1),
            },
        ];
        static REVERSED: [Effect; 2] = [BOTH[1], BOTH[0]];

        assert_eq!(meaning(&BOTH, 0).clock, Some(CounterKind::Lore));
        assert_eq!(
            meaning(&REVERSED, 0).clock,
            Some(CounterKind::Time),
            "first in the list, not first in the enum"
        );
    }

    /// **A pump of nothing but keywords is still a gift — unless the only
    /// keyword is defender.**
    ///
    /// The numbers are read as a sign and not a size, so `+1/-1` is the
    /// nothing it arithmetically is. What the keyword clause adds is the
    /// shape a trick like Rush of Blood prints: `+0/+0` and an ability. The
    /// exception is the one keyword a card hands out to make a creature
    /// *worse*, and it is spelled as a mask rather than a comparison, so a
    /// defender arriving beside flying is still a gift.
    #[test]
    fn a_pump_of_keywords_alone_is_a_gift_unless_the_keyword_is_defender() {
        let pump = |p: Amount, t: Amount, keywords| {
            meaning(
                &[Effect::PumpTarget {
                    power: p,
                    toughness: t,
                    keywords,
                    duration: Duration::UntilEndOfTurn,
                }],
                0,
            )
            .benefit
        };
        let zero = Amount::Fixed(0);

        assert_eq!(
            pump(Amount::Fixed(3), Amount::Fixed(3), KeywordSet::EMPTY),
            1
        );
        assert_eq!(
            pump(
                Amount::NegXFixed(2),
                Amount::NegXFixed(2),
                KeywordSet::EMPTY
            ),
            -1
        );
        assert_eq!(
            pump(Amount::Fixed(1), Amount::NegXFixed(1), KeywordSet::EMPTY),
            0,
            "the numbers are a sign and not a size"
        );
        assert_eq!(
            pump(zero, zero, KeywordSet::FLYING),
            1,
            "Rush of Blood's shape: no numbers and an ability"
        );
        assert_eq!(
            pump(zero, zero, KeywordSet::DEFENDER),
            0,
            "the one keyword handed out to make a creature worse"
        );
        assert_eq!(
            pump(zero, zero, KeywordSet::DEFENDER.union(KeywordSet::FLYING)),
            1,
            "and it is a mask, so a defender beside flying is still a gift"
        );
    }

    /// The magnitude and the sign are read separately, and the sign is
    /// `Amount::is_negative` rather than a list of the negative variants —
    /// this was such a list, and the next negative amount added to the DSL
    /// would have been read here as a bonus, silently, in a heuristic
    /// nobody asserts a sign on.
    #[test]
    fn an_amount_carries_its_sign_from_the_dsl_and_not_from_a_list_here() {
        assert_eq!(amount(Amount::Fixed(3), 0), 3);
        assert_eq!(amount(Amount::NegXFixed(3), 0), -3);
        assert_eq!(amount(Amount::X, 2), 2);
        assert_eq!(amount(Amount::NegX, 2), -2);
        assert_eq!(amount(Amount::DoubleX, 2), 4);
        assert_eq!(amount(Amount::XPlusCommanderCasts, 2), 2);
    }

    /// `Negated` is a wrapper rather than a variant of its own, so it
    /// negates whatever the inner amount already was — including one that
    /// was negative, which is the case a sign-flipping flag gets wrong.
    #[test]
    fn negation_composes_with_an_amount_that_is_already_negative() {
        assert_eq!(amount(Amount::Negated(&Amount::Fixed(2)), 0), -2);
        assert_eq!(
            amount(Amount::Negated(&Amount::NegX), 3),
            3,
            "two negations are a bonus again"
        );
    }

    /// A count this reader cannot evaluate answers zero rather than a
    /// guess: the heuristic is allowed to undervalue a card it cannot read
    /// and is not allowed to invent a number for it.
    #[test]
    fn an_amount_this_reader_cannot_evaluate_is_worth_nothing() {
        assert_eq!(amount(Amount::TargetPower, 5), 0);
        assert_eq!(amount(Amount::TargetCmc, 5), 0);
    }

    /// The magnitude is a `u32` and the value an `i32`, so the conversion
    /// saturates rather than wrapping — a wrap would turn the largest bonus
    /// in the game into a penalty.
    #[test]
    fn an_amount_too_large_for_the_value_saturates() {
        assert_eq!(amount(Amount::Fixed(u32::MAX), 0), i32::MAX);
        assert_eq!(amount(Amount::X, u32::MAX), i32::MAX);
        assert_eq!(amount(Amount::NegXFixed(u32::MAX), 0), -i32::MAX);
    }

    #[test]
    fn an_extra_turn_with_a_loss_is_not_a_free_turn() {
        let risk = meaning(
            &[Effect::ExtraTurnWithEndStep {
                effects: &[Effect::LoseGame],
            }],
            0,
        );
        assert!(risk.value < 0);
        assert!(meaning(&[Effect::TakeExtraTurn], 0).value > 0);
    }

    #[test]
    fn picking_from_the_top_has_the_same_value_whichever_end_keeps_the_rest() {
        let bottom = meaning(
            &[Effect::LookAtTopPick {
                count: Amount::Fixed(5),
                pick: 1,
                random: false,
            }],
            0,
        );
        let top = meaning(
            &[Effect::LookAtTopPickThenReorder {
                count: Amount::Fixed(5),
                pick: 1,
            }],
            0,
        );

        assert!(bottom.value > 0);
        assert_eq!(top.value, bottom.value);
    }
}
