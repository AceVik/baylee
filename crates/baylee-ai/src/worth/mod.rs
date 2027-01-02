//! What using an ability is worth on this board, net of what it costs.
//!
//! One measure for three questions that used to be answered three ways:
//! whether an activation is worth taking, which loyalty ability a deep
//! profile uses, and which target an activation names once it is taken. The
//! first was a whitelist of effects that are gains wherever they land, so an
//! ability that is good or bad according to its target — a Wasteland, a Maze
//! of Ith, a Recurring Nightmare, an equip — was one the agent never took;
//! the third ranked candidates by the sign of the effect list, so even an
//! ability taken for the right target would have pointed wherever that sign
//! sent it. Now both ask [`HeuristicAgent::effects_worth`] of the same
//! candidates, and the target named is the one the activation was valued
//! for.
//!
//! The currency is this crate's usual one: a card drawn is [`CARD`],
//! [`crate::tactics::material`] prices a permanent, a point of life is
//! [`life_price`]. What the table cannot read is `None`, never a guess: an
//! effect, amount, target shape or cost part without a row here leaves the
//! whole ability alone, so a mechanic added tomorrow is inert rather than
//! misplayed. An effect with a row but nothing to act on — no target, no
//! object — is worth `Some(0)`, which keeps "can this be read?" a question
//! about the table and not about the board.

use baylee_cards_dsl::{
    AbilityDef, Amount, Cost, CostDeed, CostPart, CounterDonor, CounterKind, Duration, Effect,
    Filter, KeywordSet, Modifier, PlayerRel, TargetReq, TargetSpec, Trigger, ZoneRef, ZoneSel,
};
use baylee_core::ids::{Defender, ObjectId, PlayerId};
use baylee_core::types::TypeSet;
use baylee_engine::engine::{OfferedToken, OfferedTokens};
use baylee_view::{
    ObjectStatus, PermanentMark, Phase, PlayerView, PublicObject, StackItem, Step, TargetRef,
};

use crate::HeuristicAgent;
use crate::activate::printed_list;
use crate::combat::{self, Fighter};
use crate::tactics::material;

pub(crate) mod ask_players;
mod faced_choice;
mod joint_return;
mod landwalk;
mod lane_effects;
mod lane_effects2;
mod linked_exile;
mod loyalty_x;
mod next_spell;
mod permissions;
mod play_remembered;
pub(crate) mod price_copies;
mod run_charges;
mod tokens;

pub(crate) use landwalk::subtype_choice;

/// Match engine counter identities to their public representation.
pub(crate) fn counter_view(kind: CounterKind) -> baylee_view::CounterKind {
    use baylee_view::CounterKind as V;
    match kind {
        CounterKind::Plus { power, toughness } => V::Plus { power, toughness },
        CounterKind::Minus { power, toughness } => V::Minus { power, toughness },
        CounterKind::Loyalty => V::Loyalty,
        CounterKind::Lore => V::Lore,
        CounterKind::Time => V::Time,
        CounterKind::Charge => V::Charge,
        CounterKind::Poison => V::Poison,
        CounterKind::Energy => V::Energy,
        CounterKind::Rad => V::Rad,
        CounterKind::Lifelink => V::Lifelink,
        CounterKind::Deathtouch => V::Deathtouch,
        CounterKind::Level => V::Level,
        CounterKind::Flying => V::Flying,
        CounterKind::Shadow => V::Shadow,
        CounterKind::Indestructible => V::Indestructible,
        CounterKind::FirstStrike => V::FirstStrike,
        CounterKind::DoubleStrike => V::DoubleStrike,
        CounterKind::Haste => V::Haste,
        CounterKind::Hexproof => V::Hexproof,
        CounterKind::Menace => V::Menace,
        CounterKind::Reach => V::Reach,
        CounterKind::Trample => V::Trample,
        CounterKind::Vigilance => V::Vigilance,
        CounterKind::Hone => V::Hone,
        CounterKind::Stun => V::Stun,
        CounterKind::Finality => V::Finality,
        CounterKind::Bore => V::Bore,
        CounterKind::Shield => V::Shield,
        CounterKind::Defense => V::Defense,
        CounterKind::Custom(id) => V::Custom(u32::from(id)),
    }
}

pub(crate) fn counter_from_view(kind: baylee_view::CounterKind) -> Option<CounterKind> {
    use baylee_view::CounterKind as V;
    Some(match kind {
        V::Plus { power, toughness } => CounterKind::Plus { power, toughness },
        V::Minus { power, toughness } => CounterKind::Minus { power, toughness },
        V::Loyalty => CounterKind::Loyalty,
        V::Lore => CounterKind::Lore,
        V::Time => CounterKind::Time,
        V::Charge => CounterKind::Charge,
        V::Poison => CounterKind::Poison,
        V::Energy => CounterKind::Energy,
        V::Rad => CounterKind::Rad,
        V::Lifelink => CounterKind::Lifelink,
        V::Deathtouch => CounterKind::Deathtouch,
        V::Level => CounterKind::Level,
        V::Flying => CounterKind::Flying,
        V::Shadow => CounterKind::Shadow,
        V::Indestructible => CounterKind::Indestructible,
        V::FirstStrike => CounterKind::FirstStrike,
        V::DoubleStrike => CounterKind::DoubleStrike,
        V::Haste => CounterKind::Haste,
        V::Hexproof => CounterKind::Hexproof,
        V::Menace => CounterKind::Menace,
        V::Reach => CounterKind::Reach,
        V::Trample => CounterKind::Trample,
        V::Vigilance => CounterKind::Vigilance,
        V::Hone => CounterKind::Hone,
        V::Stun => CounterKind::Stun,
        V::Finality => CounterKind::Finality,
        V::Bore => CounterKind::Bore,
        V::Shield => CounterKind::Shield,
        V::Defense => CounterKind::Defense,
        V::Custom(id) => CounterKind::Custom(u16::try_from(id).ok()?),
    })
}

/// A card drawn: the unit the rest is measured against.
const CARD: i64 = 400;
/// Drawing from an empty library (CR 704.5b), or making an opponent do it.
const DECKED: i64 = 100_000;
/// Damage, an attack or a draw that ends the game.
pub(crate) const LETHAL: i64 = 50_000;
/// A trigger that fires on a draw, for its controller: Sheoldred, the
/// Apocalypse's life on either side of the table, Orcish Bowmasters' ping.
/// A trigger works for whoever controls it, which is the whole reading.
const PUNISH: i64 = 150;
/// A loyalty counter, the price a planeswalker's ability is paid in.
const LOYALTY: i64 = 45;
/// The least an activation must be worth, net of its cost, to be taken.
///
/// Above zero so that a use worth nothing — a type change alone, a
/// symmetric draw — is not taken for the rounding, and small so that a
/// mana the seat would not otherwise spend buys what it can.
pub(crate) const THRESHOLD: i64 = 25;

/// A change to a creature: power, toughness and the keyword bits it gains.
type Pump = (i32, i32, u128);

/// Which end of the measure a target is taken from.
///
/// A seat aims its own spells and abilities at what is worth most to it.
/// A controller deciding for a player it plays against (CR 724.5) aims that
/// player's at what is worth least to them, by the same measure read from
/// their side of the table ([`crate::controlled`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pick {
    /// The target worth most to the seat the view belongs to.
    Best,
    /// The target worth least to it.
    Worst,
}

/// What an ability's effects are pointed at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Aim {
    /// An ability that targets nothing: "it" is its source (CR 113.7).
    Source,
    /// "Up to one" with none named: the target's half does nothing.
    Nothing,
    /// A permanent, a card in a graveyard or a spell.
    Object(ObjectId),
    /// A player.
    Player(PlayerId),
}

/// Where an ability comes from: the object `This` names, and that object
/// as the view shows it when it is on the table. A card in hand has an id
/// and no public object.
#[derive(Clone, Copy)]
pub(crate) struct Origin<'a> {
    pub id: ObjectId,
    pub object: Option<&'a PublicObject>,
}

/// The projected token count follows a sequence into its conditional branches.
/// It is local to one valuation; no simulated or hidden engine state is read.
#[derive(Clone, Copy)]
struct Evaluation<'a> {
    origin: Origin<'a>,
    aim: Aim,
    x: u32,
    created_tokens: i64,
    die_range: Option<(i64, i64)>,
    chosen_number: Option<i64>,
    energy_gained: i64,
    event_player: Option<PlayerId>,
    event_object: Option<ObjectId>,
}

impl<'a> Origin<'a> {
    pub(crate) fn of(view: &'a PlayerView, id: ObjectId) -> Self {
        Self {
            id,
            object: view.object(id),
        }
    }
}

/// Whether `o` is sacrificed the moment a spell or ability targets it:
/// "When this creature becomes the target of a spell or ability, sacrifice
/// it", printed (an Illusion) or given to a clone by the card under it
/// (Phantasmal Image's `CopyMod::GrantAbility`, which the copied rules the
/// view names do not carry).
pub(crate) fn dies_when_targeted(o: &PublicObject) -> bool {
    let sacrificed = |ability: &AbilityDef| {
        matches!(
            ability,
            AbilityDef::Triggered {
                trigger: Trigger::BecomesTarget
                    | Trigger::BecomesTargetEx {
                        target: Some(Filter::This),
                        source: baylee_cards_dsl::TargetSourceKind::SpellOrAbility
                            | baylee_cards_dsl::TargetSourceKind::Spell,
                        source_controller: None,
                        first_time_each_turn: false,
                        ..
                    },
                effects,
                ..
            } if effects.iter().any(|e| matches!(e, Effect::SacrificeSelf))
        )
    };
    if printed_list(o).iter().any(sacrificed) {
        return true;
    }
    o.card
        .and_then(|card| baylee_cards::by_index(card.index))
        .is_some_and(|def| {
            def.abilities_for_face(0).iter().any(|ability| match ability {
                AbilityDef::CopyOnEnter { mods, .. } | AbilityDef::CopyOnEnterUntilEot { mods, .. } => {
                    mods.iter().any(|m| {
                        matches!(m, baylee_cards_dsl::CopyMod::GrantAbility(granted) if sacrificed(granted))
                    })
                }
                _ => false,
            })
        })
}

/// How much mana one activation of a mana ability pours on this board, read
/// off its one `AddMana` (CR 106.1, 605.1a): a fixed number, a count of the
/// battlefield the view shows whole — Harabaz Druid's "X mana of any one
/// color, where X is the number of Allies you control" — or the counters on
/// the permanent itself: City of Shadows' "{C} for each storage counter".
///
/// `None` wherever the view cannot count it, which is the answer a planner
/// must get: an `{X}` the activation announces, a target's mana value, a
/// sacrificed card's, a filter the view cannot read (a type chosen as the
/// permanent entered). Counting those would plan mana that never arrives
/// and strand a half-tapped board mid-cast.
///
/// Shared by the client's planner (`manasources`) and the house AI's
/// (`policy::offers`), so the two count the same tap the same way.
#[must_use]
pub fn mana_poured(view: &PlayerView, source: ObjectId, effects: &[Effect]) -> Option<u8> {
    let mut amounts = effects.iter().filter_map(|effect| match effect {
        Effect::AddMana { amount, .. } => Some(*amount),
        _ => None,
    });
    let amount = amounts.next()?;
    if amounts.next().is_some() {
        return None;
    }
    if let Amount::CountersOnSource(kind) = amount {
        let kind = counter_view(kind);
        let on_it = view.object(source)?.counters.iter();
        let held = on_it
            .filter(|c| c.kind == kind)
            .map(|c| c.count)
            .sum::<u16>();
        return Some(u8::try_from(held).unwrap_or(u8::MAX));
    }
    if matches!(amount, Amount::DistinctCounterKindsOnSource) {
        let kinds = view
            .object(source)?
            .counters
            .iter()
            .filter(|c| c.count > 0)
            .count();
        return Some(u8::try_from(kinds).unwrap_or(u8::MAX));
    }
    if !countable(amount) {
        return None;
    }
    let poured = HeuristicAgent::new(crate::AIProfile::STEADY).count(
        view,
        Origin::of(view, source),
        amount,
        Aim::Source,
        0,
    )?;
    Some(u8::try_from(poured.max(0)).unwrap_or(u8::MAX))
}

/// Whether `amount` is made only of numbers and battlefield counts, the two
/// things a view can answer before the ability is activated.
fn countable(amount: Amount) -> bool {
    match amount {
        Amount::Fixed(_)
        | Amount::LifeTotal(_)
        | Amount::SourcePower
        | Amount::GreatestPowerAmong(_)
        | Amount::GreatestToughnessAmong(_)
        | Amount::GreatestManaValueAmong(_)
        | Amount::DistinctPowersAmong(_)
        | Amount::TotalCountersOnSource
        | Amount::DistinctCounterKindsOnSource
        | Amount::HighestOpponentHandSize => true,
        Amount::TotalCountersAmong { controller, .. } => matches!(
            controller,
            None | Some(PlayerRel::You | PlayerRel::EachOpponent)
        ),
        Amount::CountOf { zone, .. } => matches!(zone, ZoneSel::Battlefield),
        Amount::DistinctManaValuesInZone { zone, .. } => matches!(
            zone,
            ZoneSel::Battlefield
                | ZoneSel::GraveyardYou
                | ZoneSel::GraveyardAll
                | ZoneSel::GraveyardOpponents
                | ZoneSel::ExileAll
        ),
        Amount::Plus { base, .. } | Amount::Times { base, .. } | Amount::Divided { base, .. } => {
            countable(*base)
        }
        Amount::Sum { left, right } => countable(*left) && countable(*right),
        _ => false,
    }
}

/// What a point of `player`'s life is worth to them: little at twenty, a
/// great deal at five.
pub(crate) fn life_price(view: &PlayerView, player: PlayerId) -> i64 {
    match view.seat(player).map_or(20, |s| s.life) {
        ..=5 => 150,
        6..=10 => 60,
        _ => 30,
    }
}

/// `n` damage or life loss to `player`, as it is worth to that player.
fn hurt(view: &PlayerView, player: PlayerId, n: i64) -> i64 {
    if n <= 0 {
        return 0;
    }
    if view.seat(player).is_some_and(|s| i64::from(s.life) <= n) {
        LETHAL
    } else {
        n * life_price(view, player)
    }
}

fn has(o: &PublicObject, k: KeywordSet) -> bool {
    o.keywords & k.bits() != 0
}

fn creature(o: &PublicObject) -> bool {
    o.types.contains(TypeSet::CREATURE)
}

/// Able to attack this turn, as the view says it.
fn can_attack(o: &PublicObject) -> bool {
    creature(o)
        && !o.status.contains(ObjectStatus::TAPPED)
        && !o.status.contains(ObjectStatus::PHASED_OUT)
        && (!o.summoning_sick || has(o, KeywordSet::HASTE))
        && !has(o, KeywordSet::DEFENDER)
        && o.power.unwrap_or(0) > 0
}

/// Whether `o` makes mana when tapped, so a tap of it is a mana spent.
pub(crate) fn makes_mana(o: &PublicObject) -> bool {
    o.granted_mana.is_some()
        || baylee_client_core::manaplan::basic_land_color(&o.subtypes).is_some()
        || printed_list(o).iter().any(|a| {
            matches!(
                a,
                AbilityDef::Activated {
                    mana_ability: true,
                    ..
                } | AbilityDef::ActivatedConditional {
                    mana_ability: true,
                    ..
                } | AbilityDef::ModalActivated {
                    mana_ability: true,
                    ..
                }
            )
        })
}

impl HeuristicAgent {
    /// Net worth of activating `def` from `origin` now, at its best target;
    /// `None` where any part of it cannot be read.
    ///
    /// A loyalty ability's price is loyalty, and a walker that pays its last
    /// counter is a card spent (CR 704.5i); both are the numbers the deep
    /// profiles used before this measure existed.
    pub(crate) fn activation_worth(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        def: &AbilityDef,
    ) -> Option<i64> {
        self.activation_worth_with_mana(view, origin, def, None, Pick::Best)
    }

    /// [`Self::activation_worth`] priced at an explicit engine-published
    /// mana cost (`legal.unpaid_abilities`) so cost reductions from dynamic or
    /// temporary effects are reflected in net activation worth.
    pub(crate) fn activation_worth_at_price(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        def: &AbilityDef,
        mana_price: baylee_core::mana::ManaCost,
    ) -> Option<i64> {
        self.activation_worth_with_mana(view, origin, def, Some(mana_price), Pick::Best)
    }

    /// [`Self::activation_worth`] with the target taken from either end of
    /// the measure: `Pick::Worst` is what the activation is worth to this
    /// seat when somebody else chooses its target against it (CR 724.5).
    pub(crate) fn activation_worth_at(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        def: &AbilityDef,
        pick: Pick,
    ) -> Option<i64> {
        self.activation_worth_with_mana(view, origin, def, None, pick)
    }

    fn effective_cost_worth(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        def: &AbilityDef,
        cost: &Cost,
        mana_override: Option<baylee_core::mana::ManaCost>,
    ) -> Option<i64> {
        let effective_cost = Cost {
            mana: mana_override.unwrap_or_else(|| {
                crate::policy::effective_activation_mana(view, origin.id, def, cost.mana)
            }),
            parts: cost.parts,
        };
        self.cost_worth(view, origin, &effective_cost)
    }

    fn activation_worth_with_mana(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        def: &AbilityDef,
        mana_override: Option<baylee_core::mana::ManaCost>,
        pick: Pick,
    ) -> Option<i64> {
        match def {
            AbilityDef::Activated {
                cost,
                effects,
                targets,
                second_targets,
                third_targets,
                mana_ability: false,
                ..
            }
            | AbilityDef::ActivatedConditional {
                cost,
                effects,
                targets,
                second_targets,
                third_targets,
                mana_ability: false,
                ..
            } => {
                if let [Effect::SacrificeAndReturnTogether] = effects {
                    if pick == Pick::Worst {
                        return None;
                    }
                    let gain = self.joint_return_worth(
                        view,
                        origin,
                        targets.as_ref(),
                        second_targets.as_ref(),
                    )?;
                    return Some(
                        gain - self.effective_cost_worth(view, origin, def, cost, mana_override)?,
                    );
                }
                if second_targets.is_some() || third_targets.is_some() {
                    return None;
                }
                // Setup permissions must leave enough resources for the spell
                // they enable. Their printed costs are otherwise priced below,
                // after the effects have been evaluated in isolation.
                let gain = match *effects {
                    [
                        Effect::CreateContinuousEffect { modifier, .. }
                        | Effect::AddTempModifier { modifier, .. }
                        | Effect::AddGlobalTempModifier { modifier, .. },
                    ] => permissions::worth(self, view, origin, modifier, cost),
                    _ => None,
                }
                .or_else(|| {
                    self.aimed(view, origin, effects, targets.as_ref(), 0, pick)
                        .map(|(gain, _)| gain)
                })?;
                Some(gain - self.effective_cost_worth(view, origin, def, cost, mana_override)?)
            }
            AbilityDef::Loyalty {
                cost: AbilityDef::LOYALTY_MINUS_X,
                ..
            } => (pick == Pick::Best)
                .then(|| self.loyalty_x(view, origin, def, u32::MAX))
                .flatten()
                .map(|(worth, _)| worth),
            AbilityDef::Loyalty {
                cost,
                effects,
                targets,
                second_targets,
                third_targets,
            } => {
                // A walker's text this table cannot read is still a walker's
                // text: its plus is loyalty gained, and ticking it is what
                // keeps the card alive. So an unread ability is weighed the
                // way the deep profiles weighed every loyalty ability before
                // this table existed (`effect_value`), not left alone — left
                // alone, Teferi, Time Raveler's +1 and Karn, the Great
                // Creator's +1 were never used and both walkers spent
                // themselves on their minus.
                let aimed = if second_targets.is_some() || third_targets.is_some() {
                    None
                } else {
                    self.aimed(view, origin, effects, targets.as_ref(), 0, pick)
                };
                // The unread fallback is a guess at what the walker's own
                // controller would get from it, which says nothing about
                // what the ability does aimed against them.
                if aimed.is_none() && pick == Pick::Worst {
                    return None;
                }
                let gain = aimed.map_or_else(|| self.effect_value(view, effects), |(gain, _)| gain);
                Some(gain + self.loyalty_spent(view, origin, i64::from(*cost)))
            }
            AbilityDef::Unearth { cost } if pick == Pick::Best => {
                let obj = origin.object?;
                let gain = i64::from(obj.power.unwrap_or(0).max(0)) * 120 + 80;
                Some(gain - self.effective_cost_worth(view, origin, def, cost, mana_override)?)
            }
            AbilityDef::Encore { cost } if pick == Pick::Best => {
                let obj = origin.object?;
                let opponents = view
                    .seats
                    .iter()
                    .filter(|s| self.hostile(s.player, view.seat) && !s.has_lost())
                    .count() as i64;
                if opponents == 0 {
                    return None;
                }
                let gain = opponents * (i64::from(obj.power.unwrap_or(0).max(0)) * 120 + 80);
                Some(gain - self.effective_cost_worth(view, origin, def, cost, mana_override)?)
            }
            // This includes modal activations: their chosen mode is not bound
            // yet, so valuing all modes as if they resolve together is wrong.
            _ => None,
        }
    }

    /// Net worth of turning a face-down permanent (`source`) face up now.
    pub(crate) fn turn_face_up_worth(&self, view: &PlayerView, source: ObjectId) -> Option<i64> {
        let obj = view.object(source).filter(|o| o.status.is_face_down())?;
        let card = obj.card?;
        let def = baylee_cards::by_index(card.index)?;
        let f = def.faces.get(usize::from(card.face))?;
        let (mana, parts, is_mega) = f.turn_face_up_cost()?;
        let cost = baylee_cards_dsl::Cost { mana, parts };
        let mega = i64::from(u8::from(is_mega));
        let dp = i64::from(f.power.unwrap_or(2)) + mega - 2;
        let dt = i64::from(f.toughness.unwrap_or(2)) + mega - 2;
        let origin = Origin::of(view, source);
        let trigger_bonus: i64 = def
            .abilities_for_face(usize::from(card.face))
            .iter()
            .filter_map(|a| match a {
                AbilityDef::Triggered {
                    trigger: Trigger::TurnedFaceUp,
                    effects,
                    targets,
                    ..
                } => self
                    .aimed(view, origin, effects, targets.as_ref(), 0, Pick::Best)
                    .map(|(g, _)| g),
                _ => None,
            })
            .sum();
        let stat_gain = (dp.max(0) * 100)
            + (dt.max(0) * 50)
            + i64::from(f.keywords.bits().count_ones()) * 60
            + trigger_bonus;
        Some(stat_gain - self.cost_worth(view, origin, &cost)?)
    }

    /// The damage that can reach `walker` in its controller's opponents'
    /// next combat: the power of every creature of theirs that can attack.
    /// Blockers are not subtracted — a blocker spent on a walker is not
    /// free, and the question is whether the walker is in reach at all.
    fn reach(&self, view: &PlayerView, walker: &PublicObject) -> i64 {
        view.battlefield
            .iter()
            .filter(|c| {
                self.hostile(c.controller, walker.controller)
                    && creature(c)
                    && !has(c, KeywordSet::DEFENDER)
            })
            .map(|c| i64::from(c.power.unwrap_or(0).max(0)))
            .sum()
    }

    /// The best of what `targets` may name for `effects`, and its worth.
    ///
    /// The candidates are this seat's own reading of the target words, so
    /// they can include one the engine will not offer (protection, say); the
    /// target question is answered from the engine's offer by the same
    /// measure, so a miss here costs a slightly wrong estimate and never a
    /// target that disagrees with it.
    pub(crate) fn aimed_worth(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        effects: &[Effect],
        targets: Option<&TargetReq>,
        x: u32,
    ) -> Option<(i64, Aim)> {
        self.aimed(view, origin, effects, targets, x, Pick::Best)
    }

    /// The best or the worst of what `targets` may name for `effects`, to
    /// this seat, and its worth; ties keep the first in view order either
    /// way.
    fn aimed(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        effects: &[Effect],
        targets: Option<&TargetReq>,
        x: u32,
        pick: Pick,
    ) -> Option<(i64, Aim)> {
        let Some(req) = targets else {
            return Some((
                self.effects_worth(view, origin, effects, Aim::Source, x)?,
                Aim::Source,
            ));
        };
        let mut aims = self.aims(view, origin, &req.spec)?;
        if req.min == 0 {
            aims.push(Aim::Nothing);
        }
        aims.into_iter()
            .filter_map(|aim| Some((self.effects_worth(view, origin, effects, aim, x)?, aim)))
            .fold(None, |kept: Option<(i64, Aim)>, next| match kept {
                Some(k) if pick == Pick::Best && k.0 >= next.0 => Some(k),
                Some(k) if pick == Pick::Worst && k.0 <= next.0 => Some(k),
                _ => Some(next),
            })
    }

    /// Everything `spec` could name on this board, in view order.
    pub(crate) fn aims(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        spec: &TargetSpec,
    ) -> Option<Vec<Aim>> {
        let me = view.seat;
        let live = || {
            view.seats
                .iter()
                .filter(|s| !s.has_lost())
                .map(|s| s.player)
        };
        // Shroud stops everyone and hexproof stops opponents (CR 702.18a,
        // 702.11b); ward is a price, and a price is still a legal target.
        let open = |o: &PublicObject| {
            !(has(o, KeywordSet::SHROUD)
                || (self.hostile(o.controller, me) && has(o, KeywordSet::HEXPROOF)))
        };
        let matching =
            |objects: &mut dyn Iterator<Item = &PublicObject>, filter: &Filter, zone: ZoneRef| {
                objects
                    .filter(|o| {
                        self.filter_matches(filter, view, o, zone, Some(origin.id)) == Some(true)
                    })
                    .map(|o| Aim::Object(o.id))
                    .collect::<Vec<_>>()
            };
        Some(match spec {
            TargetSpec::Object(filter) => matching(
                &mut view.battlefield.iter().filter(|o| open(o)),
                filter,
                ZoneRef::Battlefield,
            ),
            TargetSpec::ThisObject => vec![Aim::Object(origin.id)],
            TargetSpec::CardInGraveyard(filter, rel) => {
                let owners = self.seats(*rel, view)?;
                matching(
                    &mut view
                        .graveyards
                        .iter()
                        .flatten()
                        .filter(|o| owners.contains(&o.owner)),
                    filter,
                    ZoneRef::Graveyard,
                )
            }
            TargetSpec::Spell(filter) => matching(
                &mut view
                    .stack
                    .iter()
                    .filter(|o| !matches!(o.stack_item, Some(StackItem::Ability { .. }))),
                filter,
                ZoneRef::Stack,
            ),
            TargetSpec::Player(rel) => self
                .seats(*rel, view)?
                .into_iter()
                .map(Aim::Player)
                .collect(),
            TargetSpec::AnyPlayer => live().map(Aim::Player).collect(),
            TargetSpec::AnyOpponent => live()
                .filter(|p| self.hostile(*p, me))
                .map(Aim::Player)
                .collect(),
            TargetSpec::AnyTarget => view
                .battlefield
                .iter()
                .filter(|o| {
                    open(o)
                        && o.types
                            .intersects(TypeSet::CREATURE.union(TypeSet::PLANESWALKER))
                })
                .map(|o| Aim::Object(o.id))
                .chain(live().map(Aim::Player))
                .collect(),
            _ => return None,
        })
    }

    /// How many legal targets `req` can see in `view`, or `None` when the
    /// target specification is not one [`Self::aims`] reads.
    pub(crate) fn target_candidates(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        req: &TargetReq,
    ) -> Option<usize> {
        self.aims(view, origin, &req.spec).map(|a| a.len())
    }

    /// The worth of a list of effects run in order at `aim`.
    pub(crate) fn effects_worth(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        effects: &[Effect],
        aim: Aim,
        x: u32,
    ) -> Option<i64> {
        self.effects_worth_in(
            view,
            effects,
            &mut Evaluation {
                origin,
                aim,
                x,
                created_tokens: 0,
                die_range: None,
                chosen_number: None,
                energy_gained: 0,
                event_player: None,
                event_object: None,
            },
        )
    }

    /// Starting chapter choice for a Saga with read ahead (CR 702.155b):
    /// scores each candidate `c in min..=max` as chapter `c` now plus a
    /// discounted sum of chapters `(c + 1)..=max` on future turns, falling
    /// back to `min` when any chapter cannot be priced.
    pub(crate) fn read_ahead_chapter(
        &self,
        view: &PlayerView,
        saga: ObjectId,
        min: u32,
        max: u32,
    ) -> u32 {
        if min >= max {
            return min;
        }
        let origin = Origin::of(view, saga);
        let card_idx = origin
            .object
            .and_then(|o| o.rules.map(|r| r.card).or_else(|| o.card.map(|c| c.index)))
            .or_else(|| {
                view.hand
                    .iter()
                    .find(|c| c.id == saga)
                    .map(|c| c.card.index)
            });
        let Some(def) = card_idx.and_then(baylee_cards::by_index) else {
            return min;
        };
        let face = origin
            .object
            .and_then(|o| o.rules.map(|r| usize::from(r.face)))
            .unwrap_or(0);
        let abilities = def.abilities_for_face(face);
        let chapter_worth = |ch_num: u8| -> Option<i64> {
            let mut sum = 0i64;
            for ability in abilities {
                if !ability.saga_chapters().contains(&ch_num) {
                    continue;
                }
                let val = match ability {
                    AbilityDef::SagaChapter {
                        effects, targets, ..
                    }
                    | AbilityDef::Triggered {
                        effects,
                        targets,
                        second_targets: None,
                        third_targets: None,
                        ..
                    } => match targets {
                        None => self.effects_worth(view, origin, effects, Aim::Source, 0)?,
                        Some(req) => {
                            let candidates = self.aims(view, origin, &req.spec)?;
                            if candidates.len() < usize::from(req.min) {
                                0
                            } else {
                                let mut best = (req.min == 0).then_some(0i64);
                                for aim in candidates {
                                    let w = self.effects_worth(view, origin, effects, aim, 0)?;
                                    best = Some(best.map_or(w, |b| b.max(w)));
                                }
                                best.unwrap_or(0)
                            }
                        }
                    },
                    _ => return None,
                };
                sum = sum.saturating_add(val);
            }
            Some(sum)
        };
        let mut per_chapter = Vec::with_capacity((max - min + 1) as usize);
        for c in min..=max {
            let Ok(ch) = u8::try_from(c) else {
                return min;
            };
            let Some(val) = chapter_worth(ch) else {
                return min;
            };
            per_chapter.push((c, val));
        }
        let mut best_chapter = min;
        let mut best_score = i64::MIN;
        for (idx, &(c, now)) in per_chapter.iter().enumerate() {
            let future: i64 = per_chapter[idx + 1..]
                .iter()
                .map(|&(_, v)| v)
                .fold(0i64, i64::saturating_add);
            let score = now.saturating_add(future.saturating_mul(3) / 4);
            if score > best_score {
                best_score = score;
                best_chapter = c;
            }
        }
        best_chapter
    }

    fn effects_worth_in(
        &self,
        view: &PlayerView,
        effects: &[Effect],
        evaluation: &mut Evaluation<'_>,
    ) -> Option<i64> {
        let Evaluation { origin, aim, x, .. } = *evaluation;
        effects
            .iter()
            .enumerate()
            .try_fold(0i64, |sum, (at, effect)| {
                let worth = if let Effect::Reflexive {
                    when: when @ baylee_cards_dsl::ReflexiveEvent::Exiled(_),
                    effects: followup,
                    target,
                } = effect
                {
                    linked_exile::reflexive_worth(
                        self,
                        view,
                        origin,
                        &effects[..at],
                        *when,
                        followup,
                        *target,
                        aim,
                        x,
                    )?
                } else {
                    self.effect_worth(view, effect, evaluation)?
                };
                Some(sum.saturating_add(worth))
            })
    }

    /// The seat's reading of an amount; `None` where the view cannot say.
    pub(crate) fn count(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        amount: Amount,
        aim: Aim,
        x: u32,
    ) -> Option<i64> {
        self.count_with_chosen(view, origin, amount, aim, x, None, 0)
    }

    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    fn count_with_chosen(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        amount: Amount,
        aim: Aim,
        x: u32,
        chosen_number: Option<i64>,
        energy_gained: i64,
    ) -> Option<i64> {
        let rec = |a: Amount| {
            self.count_with_chosen(view, origin, a, aim, x, chosen_number, energy_gained)
        };
        if let Amount::Negated(inner) = amount {
            return rec(*inner).map(|n| -n);
        }
        let target = match aim {
            Aim::Object(id) => view.object(id),
            _ => None,
        };
        let magnitude = match amount {
            Amount::Fixed(n) | Amount::NegXFixed(n) => i64::from(n),
            Amount::X | Amount::NegX | Amount::TimesKicked => i64::from(x),
            Amount::DoubleX => 2 * i64::from(x),
            Amount::ResolutionChosenNumber => chosen_number?,
            Amount::CountersOnYou(CounterKind::Energy) => view.seat(view.seat).map_or(0, |s| {
                i64::from(s.energy).saturating_add(energy_gained).max(0)
            }),
            Amount::CountersOnYou(baylee_cards_dsl::counters::EXPERIENCE) => view
                .seat(view.seat)
                .map_or(0, |seat| i64::from(seat.experience)),
            Amount::RingTemptedCount(who) if self.profile.plays(crate::AIProfile::RING_BEARER) => {
                self.players(view, who, aim)?
                    .into_iter()
                    .filter_map(|player| view.seat(player))
                    .map(|seat| i64::from(seat.ring_temptations))
                    .max()
                    .unwrap_or(0)
            }
            Amount::LifeTotal(who) => self
                .players(view, who, aim)?
                .first()
                .map_or(Some(0), |player| {
                    view.seat(*player).map(|seat| i64::from(seat.life.max(0)))
                })?,
            Amount::Divided {
                base,
                divisor,
                round_up,
            } => {
                let n = rec(*base)?.max(0);
                let divisor = i64::from(divisor.get());
                n / divisor + i64::from(round_up && n % divisor != 0)
            }
            Amount::Plus { base, offset } => rec(*base)? + i64::from(offset),
            Amount::SaturatingSub { base, subtract } => (rec(*base)? - i64::from(subtract)).max(0),
            Amount::ConstantMinus { constant, subtract } => {
                (i64::from(constant) - rec(*subtract)?).max(0)
            }
            Amount::Times { base, factor } => rec(*base)?.saturating_mul(i64::from(factor)),
            Amount::Sum { left, right } => rec(*left)?.saturating_add(rec(*right)?),
            Amount::Difference { left, right } => (rec(*left)? - rec(*right)?).max(0),
            Amount::CountOf { filter, zone } => self.count_of(view, origin, filter, zone, aim)?,
            Amount::DistinctColorsAmong(filter) => i64::from(
                view.battlefield
                    .iter()
                    .filter(|o| {
                        self.filter_matches(filter, view, o, ZoneRef::Battlefield, Some(origin.id))
                            == Some(true)
                    })
                    .fold(baylee_core::color::ColorSet::EMPTY, |all, o| {
                        all.union(o.colors)
                    })
                    .len(),
            ),
            Amount::SubtypesAmong { kind, filter } => {
                use baylee_core::generated::subtypes;
                let of_kind = match kind {
                    baylee_cards_dsl::SubtypeKind::Creature => subtypes::ALL_CREATURE_TYPES,
                    baylee_cards_dsl::SubtypeKind::Planeswalker => subtypes::ALL_PLANESWALKER_TYPES,
                };
                let among: Vec<_> = view
                    .battlefield
                    .iter()
                    .filter(|o| {
                        self.filter_matches(filter, view, o, ZoneRef::Battlefield, Some(origin.id))
                            == Some(true)
                    })
                    .collect();
                let types = of_kind
                    .iter()
                    .filter(|kind| among.iter().any(|o| o.subtypes.contains(*kind)))
                    .count();
                i64::try_from(types).unwrap_or(i64::MAX)
            }
            Amount::GreatestPowerAmong(filter) => {
                self.greatest_on_battlefield(view, origin, filter, |object| {
                    i64::from(object.power.unwrap_or(0).max(0))
                })?
            }
            Amount::GreatestToughnessAmong(filter) => {
                self.greatest_on_battlefield(view, origin, filter, |object| {
                    i64::from(object.toughness.unwrap_or(0).max(0))
                })?
            }
            Amount::GreatestManaValueAmong(filter) => {
                self.greatest_on_battlefield(view, origin, filter, |object| {
                    i64::from(object.mana_value)
                })?
            }
            Amount::TotalCountersAmong {
                filter,
                controller,
                kind,
                exclude_source,
            } => {
                let seats = match controller {
                    Some(who) => Some(self.players(view, who, aim)?),
                    None => None,
                };
                let kind = kind.map(counter_view);
                view.battlefield.iter().try_fold(0i64, |total, object| {
                    if object.status.contains(ObjectStatus::PHASED_OUT)
                        || (exclude_source && object.id == origin.id)
                        || seats
                            .as_ref()
                            .is_some_and(|seats| !seats.contains(&object.controller))
                        || !self.filter_matches(
                            filter,
                            view,
                            object,
                            ZoneRef::Battlefield,
                            Some(origin.id),
                        )?
                    {
                        return Some(total);
                    }
                    let counters = object
                        .counters
                        .iter()
                        .filter(|entry| kind.is_none_or(|kind| entry.kind == kind))
                        .map(|entry| i64::from(entry.count));
                    Some(total + counters.sum::<i64>())
                })?
            }
            Amount::TotalCountersOnSource => origin
                .object?
                .counters
                .iter()
                .map(|counter| i64::from(counter.count))
                .sum(),
            Amount::DistinctCounterKindsOnSource => i64::try_from(
                origin
                    .object?
                    .counters
                    .iter()
                    .filter(|c| c.count > 0)
                    .count(),
            )
            .ok()?,
            Amount::HighestOpponentHandSize => view
                .seats
                .iter()
                .filter(|s| s.loss.is_none() && self.hostile(s.player, view.seat))
                .map(|s| i64::from(s.hand_count))
                .max()
                .unwrap_or(0),
            Amount::DistinctManaValuesInZone { zone, filter } => {
                self.distinct_mana_values_in_zone(view, origin, filter, zone, aim)?
            }
            Amount::DistinctPowersAmong(filter) => {
                let mut powers = std::collections::BTreeSet::<i64>::new();
                for o in &view.battlefield {
                    if self.filter_matches(
                        filter,
                        view,
                        o,
                        ZoneRef::Battlefield,
                        Some(origin.id),
                    )? && let Some(p) = o.power
                    {
                        powers.insert(i64::from(p));
                    }
                }
                i64::try_from(powers.len()).unwrap_or(0)
            }
            Amount::SourcePower => i64::from(origin.object?.power?),
            Amount::TappedPower if self.profile.plays(crate::AIProfile::STATION_ACTIVATION) => view
                .battlefield
                .iter()
                .filter(|o| {
                    o.id != origin.id
                        && o.controller == view.seat
                        && creature(o)
                        && !o.status.contains(ObjectStatus::TAPPED)
                })
                .filter_map(|o| o.power.map(|p| i64::from(p.max(0))))
                .max()
                .unwrap_or(0),
            Amount::TargetPower => i64::from(target?.power?),
            Amount::TargetToughness => i64::from(target?.toughness?),
            Amount::TargetCmc => i64::from(target?.mana_value),
            Amount::TotalTargetsManaValue => i64::from(target.map_or(0, |t| t.mana_value)),
            Amount::IfCondition { otherwise, .. } => {
                return rec(*otherwise);
            }
            _ => return None,
        };
        Some(if amount.is_negative() {
            -magnitude
        } else {
            magnitude
        })
    }

    fn greatest_on_battlefield(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        filter: &Filter,
        metric: impl Fn(&PublicObject) -> i64,
    ) -> Option<i64> {
        view.battlefield
            .iter()
            .filter(|o| !o.status.is_phased_out())
            .try_fold(0_i64, |best, o| {
                let matched =
                    self.filter_matches(filter, view, o, ZoneRef::Battlefield, Some(origin.id))?;
                if !matched {
                    return Some(best);
                }
                Some(best.max(metric(o)))
            })
    }

    /// How many objects in `zone` match `filter`; `None` when one of them
    /// cannot be read, since then the count is not known.
    fn count_of(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        filter: &Filter,
        zone: ZoneSel,
        aim: Aim,
    ) -> Option<i64> {
        let me = usize::from(view.seat.get());
        let (objects, zone): (Vec<&PublicObject>, ZoneRef) = match zone {
            ZoneSel::Battlefield => (view.battlefield.iter().collect(), ZoneRef::Battlefield),
            ZoneSel::GraveyardYou => (
                view.graveyards.get(me).into_iter().flatten().collect(),
                ZoneRef::Graveyard,
            ),
            ZoneSel::GraveyardOf(who) => {
                let players = self.players(view, who, aim)?;
                (
                    view.graveyards
                        .iter()
                        .enumerate()
                        .filter(|(index, _)| {
                            u8::try_from(*index)
                                .is_ok_and(|seat| players.contains(&PlayerId::new(seat)))
                        })
                        .flat_map(|(_, cards)| cards.iter())
                        .collect(),
                    ZoneRef::Graveyard,
                )
            }
            ZoneSel::GraveyardAll => (
                view.graveyards.iter().flatten().collect(),
                ZoneRef::Graveyard,
            ),
            ZoneSel::GraveyardOpponents => (
                view.graveyards
                    .iter()
                    .enumerate()
                    .filter(|&(i, _)| {
                        u8::try_from(i).is_ok_and(|p| self.hostile(PlayerId::new(p), view.seat))
                    })
                    .flat_map(|(_, g)| g.iter())
                    .collect(),
                ZoneRef::Graveyard,
            ),
            ZoneSel::HandActivePlayer if matches!(filter, Filter::Any) => {
                return view.seat(view.active).map(|s| i64::from(s.hand_count));
            }
            ZoneSel::HandYou if matches!(filter, Filter::Any) => {
                return i64::try_from(view.hand.len()).ok();
            }
            ZoneSel::LibraryYou if matches!(filter, Filter::Any) => {
                return view.seat(view.seat).map(|s| i64::from(s.library_count));
            }
            ZoneSel::ExileAll => {
                if view.exile.iter().flatten().any(|o| o.status.is_face_down()) {
                    return None;
                }
                (view.exile.iter().flatten().collect(), ZoneRef::Exile)
            }
            ZoneSel::HandYou
            | ZoneSel::HandActivePlayer
            | ZoneSel::HandChosen
            | ZoneSel::HandOf(_)
            | ZoneSel::LibraryYou
            | ZoneSel::LibraryOf(_)
            | ZoneSel::LinkedPermanents
            | ZoneSel::LinkedExile => return None,
        };
        objects.into_iter().try_fold(0i64, |n, o| {
            Some(n + i64::from(self.filter_matches(filter, view, o, zone, Some(origin.id))?))
        })
    }

    /// Number of distinct mana values among matching objects in `zone`; `None`
    /// when the view cannot inspect that zone.
    fn distinct_mana_values_in_zone(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        filter: &Filter,
        zone: ZoneSel,
        aim: Aim,
    ) -> Option<i64> {
        let me = usize::from(view.seat.get());
        let (objects, zone_ref): (Vec<&PublicObject>, ZoneRef) = match zone {
            ZoneSel::Battlefield => (view.battlefield.iter().collect(), ZoneRef::Battlefield),
            ZoneSel::GraveyardYou => (
                view.graveyards.get(me).into_iter().flatten().collect(),
                ZoneRef::Graveyard,
            ),
            ZoneSel::GraveyardOf(who) => {
                let players = self.players(view, who, aim)?;
                (
                    view.graveyards
                        .iter()
                        .enumerate()
                        .filter(|(index, _)| {
                            u8::try_from(*index)
                                .is_ok_and(|seat| players.contains(&PlayerId::new(seat)))
                        })
                        .flat_map(|(_, cards)| cards.iter())
                        .collect(),
                    ZoneRef::Graveyard,
                )
            }
            ZoneSel::GraveyardAll => (
                view.graveyards.iter().flatten().collect(),
                ZoneRef::Graveyard,
            ),
            ZoneSel::GraveyardOpponents => (
                view.graveyards
                    .iter()
                    .enumerate()
                    .filter(|&(i, _)| {
                        u8::try_from(i).is_ok_and(|p| self.hostile(PlayerId::new(p), view.seat))
                    })
                    .flat_map(|(_, g)| g.iter())
                    .collect(),
                ZoneRef::Graveyard,
            ),
            ZoneSel::ExileAll => {
                if view.exile.iter().flatten().any(|o| o.status.is_face_down()) {
                    return None;
                }
                (view.exile.iter().flatten().collect(), ZoneRef::Exile)
            }
            ZoneSel::HandYou
            | ZoneSel::HandActivePlayer
            | ZoneSel::HandChosen
            | ZoneSel::HandOf(_)
            | ZoneSel::LibraryYou
            | ZoneSel::LibraryOf(_)
            | ZoneSel::LinkedPermanents
            | ZoneSel::LinkedExile => return None,
        };
        let mut values = std::collections::BTreeSet::<u32>::new();
        for o in objects {
            if self.filter_matches(filter, view, o, zone_ref, Some(origin.id))? {
                values.insert(o.mana_value);
            }
        }
        i64::try_from(values.len()).ok()
    }

    /// The players `rel` names from this seat, with the aim filling in
    /// "target player" and "that permanent's controller".
    fn players(&self, view: &PlayerView, rel: PlayerRel, aim: Aim) -> Option<Vec<PlayerId>> {
        match (rel, aim) {
            (
                PlayerRel::Chosen
                | PlayerRel::TargetPlayerOrController
                | PlayerRel::FirstTargetPlayerOrController,
                Aim::Player(p),
            ) => Some(vec![p]),
            (
                PlayerRel::ControllerOfTarget
                | PlayerRel::TargetPlayerOrController
                | PlayerRel::FirstTargetPlayerOrController,
                Aim::Object(id),
            ) => view.object(id).map(|o| vec![o.controller]),
            (PlayerRel::OwnerOfTarget, Aim::Object(id)) => view.object(id).map(|o| vec![o.owner]),
            // "You and target opponent each draw": the seat, then its target.
            (PlayerRel::YouAndTargetOpponent, Aim::Player(p)) => Some(
                std::iter::once(view.seat)
                    .chain((p != view.seat).then_some(p))
                    .collect(),
            ),
            (PlayerRel::YouAndTargetOpponent, _) => Some(vec![view.seat]),
            (PlayerRel::Chosen | PlayerRel::ControllerOfTarget | PlayerRel::OwnerOfTarget, _) => {
                Some(Vec::new())
            }
            _ => self.seats(rel, view),
        }
    }

    /// `n` cards drawn by `player`, to this seat.
    ///
    /// The library bounds it both ways: this seat never draws the last card
    /// it has (the old whitelist's rule, kept), and an opponent made to draw
    /// more than they have loses (CR 704.5b). A draw trigger on the table
    /// works for whoever controls it.
    fn draw_worth(&self, view: &PlayerView, player: PlayerId, n: i64) -> i64 {
        let Some(seat) = view.seat(player) else {
            return 0;
        };
        if n <= 0 {
            return 0;
        }
        let library = i64::from(seat.library_count);
        let triggers = self.draw_triggers(view, player) * n;
        if player == view.seat {
            if library <= n {
                -DECKED
            } else {
                n * CARD + triggers
            }
        } else if self.hostile(player, view.seat) {
            if library < n {
                DECKED
            } else {
                -n * CARD + triggers
            }
        } else {
            n * CARD / 2 + triggers
        }
    }

    /// What one draw by `player` sets off on the table, to this seat: plus
    /// for each trigger this seat controls, minus for each an opponent does.
    fn draw_triggers(&self, view: &PlayerView, player: PlayerId) -> i64 {
        let mut sum = 0;
        for o in &view.battlefield {
            for ability in printed_list(o) {
                let AbilityDef::Triggered {
                    trigger: Trigger::Draws(rel) | Trigger::DrawsExceptFirst(rel),
                    ..
                } = ability
                else {
                    continue;
                };
                let fires = match rel {
                    PlayerRel::You => player == o.controller,
                    PlayerRel::Opponent | PlayerRel::EachOpponent => {
                        self.hostile(player, o.controller)
                    }
                    PlayerRel::EachPlayer => true,
                    _ => false,
                };
                if fires {
                    sum += if o.controller == view.seat {
                        PUNISH
                    } else if self.hostile(o.controller, view.seat) {
                        -PUNISH
                    } else {
                        0
                    };
                }
            }
        }
        sum
    }

    /// What a permanent is worth to whoever controls it.
    ///
    /// A land is not a body: it is a mana a turn, worth more the fewer its
    /// controller has, and more again when it does something besides —
    /// Wasteland's own reason to exist. Everything else is [`material`].
    pub(crate) fn permanent_worth(view: &PlayerView, o: &PublicObject) -> i64 {
        if o.types.contains(TypeSet::LAND) && !creature(o) {
            return land_worth(view, o, true);
        }
        material(o)
    }

    /// `o` leaving the battlefield for good, to this seat: nothing more for
    /// an opponent's permanent this seat's own spell is already taking.
    fn removal(&self, view: &PlayerView, o: &PublicObject) -> i64 {
        let worth = Self::permanent_worth(view, o);
        if !self.hostile(o.controller, view.seat) {
            -worth
        } else if self.answered(view, o) {
            0
        } else {
            worth
        }
    }

    /// Whether a spell or ability of this seat's on the stack is aimed at
    /// `o` to remove it: [`doomed`](Self::doomed) seen from the other side.
    ///
    /// A second answer to it is worth nothing while the first is on its way.
    /// The house cast Path to Exile at a commander, was asked again as its
    /// caster (CR 117.3c), and cast Swords to Plowshares at it as well;
    /// Swords resolved first, and Path had no target left (CR 608.2b), a
    /// card thrown away (22.10.2026). Once the first has left the stack,
    /// countered or fizzled, the second is worth its card again.
    ///
    /// An ally's answer counts as this seat's where its level plays as a
    /// team (`AIProfile::TEAM_PLAY`): a teammate's Path on its way to a
    /// creature is that creature dealt with for the whole side.
    pub(crate) fn answered(&self, view: &PlayerView, o: &PublicObject) -> bool {
        let ours = |seat| {
            seat == view.seat
                || (self.profile.plays(crate::AIProfile::TEAM_PLAY)
                    && !self.hostile(seat, view.seat))
        };
        view.stack.iter().any(|s| {
            ours(s.controller)
                && crate::tactics::stack_removes(view, s, o)
                && s.targets.iter().any(|target| match target {
                    TargetRef::Object(source) => {
                        source.object == o.id
                            && view
                                .target_object(*source)
                                .is_some_and(|target| target.is_current)
                    }
                    TargetRef::Player(_) => false,
                })
        })
    }

    /// Whether `o` is going anyway: an opponent's spell or ability on the
    /// stack points at it, or it is in a fight this combat that kills it.
    ///
    /// What a doomed permanent is worth is what it can still be spent on, so
    /// sacrificing it costs nothing and saving it is worth all of it —
    /// Sakura-Tribe Elder in front of an attacker, a Wizard under a removal
    /// spell with Riptide Laboratory untapped.
    fn doomed(&self, view: &PlayerView, o: &PublicObject) -> bool {
        let me = view.seat;
        let targeted = view.stack.iter().any(|s| {
            self.hostile(s.controller, me)
                && s.targets.iter().any(|target| match target {
                    TargetRef::Object(source) => {
                        source.object == o.id
                            && view
                                .target_object(*source)
                                .is_some_and(|target| target.is_current)
                    }
                    TargetRef::Player(_) => false,
                })
        });
        if targeted {
            return true;
        }
        if view.step != Step::DeclareBlockers {
            return false;
        }
        let Some(fo) = Fighter::from_object(o) else {
            return false;
        };
        let attacking = view.combat.attackers.iter().any(|a| a.creature == o.id);
        view.combat.blockers.iter().any(|b| {
            let (foe, dies) = if attacking && b.attacker == o.id {
                (b.blocker, true)
            } else if b.blocker == o.id {
                (b.attacker, false)
            } else {
                return false;
            };
            view.object(foe)
                .and_then(Fighter::from_object)
                .is_some_and(|ff| {
                    if dies {
                        combat::exchange(fo, ff).attacker_dies
                    } else {
                        combat::exchange(ff, fo).blocker_dies
                    }
                })
        })
    }

    /// What `o` of this seat's costs to give up: nothing when it is
    /// [`doomed`](Self::doomed), all of it otherwise.
    fn spent(&self, view: &PlayerView, o: &PublicObject, worth: i64) -> i64 {
        if self.doomed(view, o) { 0 } else { worth }
    }

    /// What sacrificing `o` gives up, the number a sacrifice cost is priced
    /// with and paid by.
    pub(crate) fn given_up(&self, view: &PlayerView, o: &PublicObject) -> i64 {
        self.spent(view, o, Self::permanent_worth(view, o))
    }

    /// What `o` entering the battlefield sets off for its controller, by
    /// the vocabulary [`crate::tactics::meaning`] reads: its own ETB
    /// triggers, never counted below zero except when a mandatory draw
    /// decks its owner.
    fn etb_worth(&self, view: &PlayerView, o: &PublicObject) -> i64 {
        printed_list(o)
            .iter()
            .map(|a| match a {
                AbilityDef::Triggered {
                    trigger: Trigger::EntersBattlefield(Filter::This),
                    effects,
                    ..
                } => {
                    let draws = crate::optional::self_draws(view, effects, 0);
                    if draws > 0
                        && view.seat(o.owner).is_some_and(|s| {
                            if o.owner == view.seat {
                                s.library_count <= draws
                            } else {
                                self.hostile(o.owner, view.seat) && s.library_count < draws
                            }
                        })
                    {
                        return -DECKED;
                    }
                    self.effect_value(view, effects).max(0)
                }
                _ => 0,
            })
            .sum()
    }

    /// `o` returned to its owner's hand.
    ///
    /// An opponent's creature sent back is the price of casting it again and
    /// the damage it would have dealt this seat before it could — at five
    /// life facing a 6/6, that is the game, and it is capped at the
    /// creature because it comes back.
    fn bounce(&self, view: &PlayerView, o: &PublicObject) -> i64 {
        let tempo = i64::from(o.mana_value) * 60 + 50;
        if self.hostile(o.controller, view.seat) {
            if self.answered(view, o) {
                return 0;
            }
            // A token does not come back (CR 111.7).
            if o.token.is_some() {
                return Self::permanent_worth(view, o);
            }
            let pressure = if creature(o) {
                hurt(view, view.seat, i64::from(o.power.unwrap_or(0).max(0))).min(material(o))
            } else {
                0
            };
            tempo + pressure
        } else if self.doomed(view, o) {
            Self::permanent_worth(view, o) - tempo
        } else {
            -tempo
        }
    }

    /// `o` exiled and returned (CR 400.7): a new object under its owner's
    /// control with its ETBs to run again and its counters gone.
    fn blink(&self, view: &PlayerView, o: &PublicObject) -> i64 {
        let me = view.seat;
        let hostile = self.hostile(o.controller, me);
        if hostile && o.token.is_some() {
            return Self::permanent_worth(view, o);
        }
        let worth = Self::permanent_worth(view, o);
        // Targeting it is what kills it: a Phantasmal Image is sacrificed as
        // the flicker is put on the stack, and the flicker then has nothing
        // to return (CR 608.2b). One of this seat's own is simply lost.
        if dies_when_targeted(o) {
            return if hostile { worth } else { -worth };
        }
        let counters: i64 = o
            .counters
            .iter()
            .map(|c| match c.kind {
                baylee_view::CounterKind::Plus { .. } => 110 * i64::from(c.count),
                baylee_view::CounterKind::Loyalty => LOYALTY * i64::from(c.count),
                _ => 0,
            })
            .sum();
        // Back under its owner's control: a permanent of this seat's that an
        // opponent was holding comes home, and one of theirs goes home.
        let homecoming = if o.owner == me && o.controller != me {
            2 * worth
        } else if o.controller == me && o.owner != me {
            -2 * worth
        } else {
            0
        };
        let own = !hostile && o.controller == me;
        let saved = if own && self.doomed(view, o) {
            worth
        } else {
            0
        };
        let fresh = self.etb_worth(view, o) - counters + self.exile_watched(view, o);
        homecoming + saved + if hostile { -fresh } else { fresh }
    }

    /// What this seat's own permanents gain from `o` being exiled from the
    /// battlefield, which a flicker does: Soulherder's "Whenever a creature
    /// is exiled from the battlefield, put a +1/+1 counter on this
    /// creature", counted at the price `blink` takes a counter away at.
    /// The exiled permanent's own watcher is not counted: it leaves, and the
    /// one that returns is a new object (CR 400.7).
    fn exile_watched(&self, view: &PlayerView, o: &PublicObject) -> i64 {
        view.battlefield
            .iter()
            .filter(|watcher| watcher.id != o.id && watcher.controller == view.seat)
            .flat_map(|watcher| printed_list(watcher).iter().map(move |a| (watcher, a)))
            .filter_map(|(watcher, ability)| match ability {
                AbilityDef::Triggered {
                    trigger, effects, ..
                } if watches_exile(trigger).and_then(|filter| {
                    self.filter_matches(filter, view, o, ZoneRef::Battlefield, Some(watcher.id))
                }) == Some(true) =>
                {
                    Some(
                        effects
                            .iter()
                            .map(|effect| match effect {
                                Effect::AddCounter {
                                    kind: CounterKind::P1P1,
                                    amount: Amount::Fixed(n),
                                } => 110 * i64::from(*n),
                                _ => 0,
                            })
                            .sum::<i64>(),
                    )
                }
                _ => None,
            })
            .sum()
    }

    /// What an equipment is worth on `c`: its statics on the equipped
    /// creature, and its triggers — a token copy of `c` each combat is `c`
    /// once more.
    ///
    /// "Equipped creature" is written `And(creature, attached to the
    /// source)` on most Equipment (Bonesplitter), which the bare match read
    /// as no static at all, so an equip was worth nothing and never paid
    /// for; from [`crate::AIProfile::EQUIPMENT_AND_X`] it is read inside the
    /// conjunction (`target_side::enchants`).
    fn equipped(&self, view: &PlayerView, equipment: &PublicObject, c: &PublicObject) -> i64 {
        let whole = self.profile.plays(crate::AIProfile::EQUIPMENT_AND_X);
        let on_it = |filter: &Filter| {
            if whole {
                baylee_engine::target_side::enchants(filter)
            } else {
                matches!(filter, Filter::AttachedToBySource)
            }
        };
        printed_list(equipment)
            .iter()
            .map(|a| match a {
                AbilityDef::Static(s) if on_it(&s.filter) => match s.modifier {
                    Modifier::ModifyPT(p, t) => i64::from(p) * 110 + i64::from(t) * 30,
                    Modifier::AddKeyword(k) => 60 * i64::from(k.bits().count_ones()),
                    _ => 40,
                },
                AbilityDef::Triggered { effects, .. } => {
                    if effects
                        .iter()
                        .any(|e| matches!(e, Effect::CreateTokenCopyOfEquipped { .. }))
                    {
                        material(c)
                    } else {
                        self.effect_value(view, effects).max(0) / 2
                    }
                }
                _ => 0,
            })
            .sum()
    }

    /// Moving the equipment `origin` onto `c`: what it is worth there, less
    /// what it was worth where it hung, and a little more on a creature that
    /// can swing with it this turn.
    fn attach(&self, view: &PlayerView, origin: Origin<'_>, c: &PublicObject) -> i64 {
        let Some(equipment) = origin.object else {
            return 0;
        };
        if equipment.attached_to == Some(c.id) || c.controller != view.seat || !creature(c) {
            return 0;
        }
        let holder = equipment
            .attached_to
            .and_then(|id| view.object(id))
            .filter(|w| w.controller == view.seat && creature(w));
        let early =
            view.is_active(view.seat) && matches!(view.phase, Phase::Beginning | Phase::FirstMain);
        // Worth where it goes less worth where it hangs, the swing
        // included on both sides: a move back is then this move with its
        // sign turned, and the two can never both be taken. Counting the
        // swing only where it goes made every move between two creatures
        // that could attack worth the swing, and Shuko's free equip went
        // back and forth for ever (self-play mac-d001).
        let worn = |w: &PublicObject| {
            self.equipped(view, equipment, w) + if early && can_attack(w) { 50 } else { 0 }
        };
        worn(c) - holder.map_or(0, worn)
    }

    /// Prevention on a creature in combat: damage `o` deals (`from`) or is
    /// dealt, weighed by the fights it is in — or, attacking unblocked, by
    /// the player it would hit. Out of combat it prevents nothing.
    fn prevent(&self, view: &PlayerView, o: &PublicObject, from: bool) -> i64 {
        let me = view.seat;
        let attack = view.combat.attackers.iter().find(|a| a.creature == o.id);
        let foes: Vec<&PublicObject> = view
            .combat
            .blockers
            .iter()
            .filter_map(|b| {
                if attack.is_some() && b.attacker == o.id {
                    view.object(b.blocker)
                } else if b.blocker == o.id {
                    view.object(b.attacker)
                } else {
                    None
                }
            })
            .collect();
        let Some(fo) = Fighter::from_object(o) else {
            return 0;
        };
        let hostile = self.hostile(o.controller, me);
        if foes.is_empty() {
            // Blocked stays blocked when the blockers are gone (CR 509.1h),
            // and then deals its damage to nothing.
            let Some(attack) = attack.filter(|a| !a.blocked) else {
                return 0;
            };
            if !from {
                return 0;
            }
            let victim = match attack.defending {
                Defender::Player(p) => Some(p),
                Defender::Planeswalker(w) => view.object(w).map(|w| w.controller),
                Defender::Battle(_) => None,
            };
            let Some(victim) = victim else {
                return 0;
            };
            let dealt = hurt(view, victim, i64::from(fo.power.max(0)));
            return match (hostile, self.hostile(victim, me)) {
                (true, false) => dealt,
                (false, true) => -dealt,
                _ => 0,
            };
        }
        let mut value = 0;
        for foe in foes {
            let Some(ff) = Fighter::from_object(foe) else {
                continue;
            };
            let fight = if attack.is_some() {
                combat::exchange(fo, ff)
            } else {
                let e = combat::exchange(ff, fo);
                combat::Exchange {
                    attacker_dies: e.blocker_dies,
                    blocker_dies: e.attacker_dies,
                }
            };
            // `attacker_dies` is now "o dies", `blocker_dies` "foe dies".
            if from && fight.blocker_dies {
                value -= self.removal(view, foe);
            }
            if !from && fight.attacker_dies {
                value -= self.removal(view, o);
            }
        }
        value
    }

    /// What this seat's attack this turn gains from `change` — extra power,
    /// toughness and keywords per creature — as the attack planner measures
    /// an attack: each defender blocks what it can ([`combat::through_to`]).
    /// Nothing outside this seat's turn before attackers are declared.
    fn attack_gain(
        &self,
        view: &PlayerView,
        change: &dyn Fn(&PublicObject) -> Option<Pump>,
    ) -> i64 {
        self.attack_gain_for(view, change, &|_| true)
    }

    /// The same attack gain, evaluated only against defenders `affected` names.
    fn attack_gain_for(
        &self,
        view: &PlayerView,
        change: &dyn Fn(&PublicObject) -> Option<Pump>,
        affected: &dyn Fn(PlayerId) -> bool,
    ) -> i64 {
        let me = view.seat;
        let early = matches!(view.phase, Phase::Beginning | Phase::FirstMain)
            || view.phase == Phase::Combat && view.step == Step::CombatBegin;
        if !view.is_active(me) || !early {
            return 0;
        }
        let mut before = Vec::new();
        let mut after = Vec::new();
        let mut lost = 0;
        for o in view.battlefield_of(me) {
            let Some(mut f) = Fighter::from_object(o) else {
                continue;
            };
            let delta = change(o);
            if can_attack(o) {
                before.push(f);
            }
            if let Some((p, t, k)) = delta {
                f.power += p;
                f.toughness += t;
                f.keywords |= k;
                // A change that leaves no toughness is the creature, not
                // an attack (CR 704.5f, and 704.5g for the damage it has
                // already taken). Flowstone Hellion's `+1/-1`, taken one
                // resolution at a time, walked a 3/3 into a 6/0.
                let lethal = i32::from(o.toughness.unwrap_or(0)) + t <= 0
                    || f.toughness <= 0 && !has(o, KeywordSet::INDESTRUCTIBLE);
                if t < 0 && lethal {
                    lost += self.removal(view, o);
                    continue;
                }
            }
            if f.power > 0 && can_attack(o) {
                after.push(f);
            }
        }
        view.seats
            .iter()
            .filter(|s| !s.has_lost() && self.hostile(s.player, me) && affected(s.player))
            .map(|s| {
                let a = i64::from(combat::through_to(view, &before, s.player));
                let b = i64::from(combat::through_to(view, &after, s.player));
                hurt(view, s.player, b) - hurt(view, s.player, a)
            })
            .max()
            .unwrap_or(0)
            + lost
    }

    /// Power, toughness and keywords given to `objects` for `duration`.
    ///
    /// For good, it is a bigger body. Until the turn ends, it is what it
    /// adds to this turn's attack and nothing else: a pump in the second
    /// main does nothing, and one in combat is not modelled yet.
    fn pump(
        &self,
        view: &PlayerView,
        objects: &[&PublicObject],
        (power, toughness, keywords): Pump,
        duration: Duration,
    ) -> i64 {
        if matches!(
            duration,
            Duration::Indefinitely
                | Duration::Perpetual
                | Duration::WhileSourceOnBattlefield
                | Duration::WhileYouControlSource
                | Duration::UntilCastFromExile
        ) {
            let each = i64::from(power) * 110
                + i64::from(toughness) * 30
                + 60 * i64::from(keywords.count_ones());
            return objects
                .iter()
                .filter(|o| creature(o))
                .map(|o| {
                    if self.hostile(o.controller, view.seat) {
                        -each
                    } else {
                        each
                    }
                })
                .sum();
        }
        let ids: Vec<ObjectId> = objects.iter().map(|o| o.id).collect();
        let early = view.is_active(view.seat)
            && (matches!(view.phase, Phase::Beginning | Phase::FirstMain)
                || view.phase == Phase::Combat && view.step == Step::CombatBegin);
        let mut total = self.attack_gain(view, &|o| {
            ids.contains(&o.id).then_some((power, toughness, keywords))
        });
        let pure_debuff = power <= 0 && toughness <= 0 && keywords == 0;
        for &o in objects.iter().filter(|o| creature(o)) {
            let left = i32::from(o.toughness.unwrap_or(0));
            let lethal = toughness < 0
                && (left + toughness <= 0
                    || (!has(o, KeywordSet::INDESTRUCTIBLE)
                        && left - i32::from(o.damage) + toughness <= 0));
            if self.hostile(o.controller, view.seat) {
                total += if lethal {
                    self.removal(view, o)
                } else if pure_debuff {
                    if self.answered(view, o) {
                        0
                    } else {
                        -i64::from(power) * 20 - i64::from(toughness) * 15
                    }
                } else {
                    -(i64::from(power.max(0)) * 30
                        + i64::from(toughness.max(0)) * 10
                        + 30 * i64::from(keywords.count_ones()))
                };
            } else if !early && lethal {
                total += self.removal(view, o);
            } else if pure_debuff && !lethal && (power < 0 || toughness < 0) {
                total += i64::from(power) * 20 + i64::from(toughness) * 15;
            }
        }
        total
    }

    /// Counters put on `o`, to this seat.
    pub(crate) fn counters(
        &self,
        view: &PlayerView,
        o: &PublicObject,
        kind: CounterKind,
        n: i64,
    ) -> Option<i64> {
        let sign = if self.hostile(o.controller, view.seat) {
            -1
        } else {
            1
        };
        Some(match kind {
            CounterKind::Plus { power, toughness } if creature(o) => {
                sign * n * (i64::from(power) * 110 + i64::from(toughness) * 30)
            }
            CounterKind::Minus { toughness, .. } if creature(o) => {
                let left = i64::from(o.toughness.unwrap_or(0)) - i64::from(o.damage);
                if n * i64::from(toughness) >= left {
                    -self.removal(view, o)
                } else {
                    -sign * n * 100
                }
            }
            CounterKind::Plus { .. } | CounterKind::Minus { .. } => 0,
            CounterKind::Loyalty => sign * n * LOYALTY,
            CounterKind::Charge
            | CounterKind::Level
            | CounterKind::Energy
            | CounterKind::Lifelink => sign * n * 40,
            CounterKind::Flying
            | CounterKind::Deathtouch
            | CounterKind::Shadow
            | CounterKind::Indestructible
            | CounterKind::FirstStrike
            | CounterKind::DoubleStrike
            | CounterKind::Haste
            | CounterKind::Hexproof
            | CounterKind::Menace
            | CounterKind::Reach
            | CounterKind::Trample
            | CounterKind::Vigilance => {
                let keyword = kind.keyword()?;
                if n <= 0 || has(o, keyword) {
                    0
                } else {
                    let worth = match kind {
                        CounterKind::Indestructible | CounterKind::DoubleStrike => 120,
                        CounterKind::Hexproof => 100,
                        CounterKind::Flying
                        | CounterKind::Deathtouch
                        | CounterKind::Shadow
                        | CounterKind::FirstStrike => 80,
                        CounterKind::Menace | CounterKind::Trample | CounterKind::Vigilance => 65,
                        CounterKind::Haste | CounterKind::Reach => 50,
                        _ => 60,
                    };
                    sign * worth
                }
            }
            CounterKind::Hone => sign * n * 70,
            CounterKind::Stun => -sign * n * 60,
            CounterKind::Finality => {
                if n <= 0
                    || o.counters
                        .iter()
                        .any(|c| c.kind == baylee_view::CounterKind::Finality)
                {
                    0
                } else {
                    -sign * 40
                }
            }
            CounterKind::Poison | CounterKind::Rad => -sign * n * 50,
            // The counter alone does not identify a future damage/destruction
            // event to value; do not price it as an unconditional life gain.
            CounterKind::Shield | CounterKind::Defense => return None,
            // A clock's sign is the card's under it (`tactics::clock_score`),
            // and a custom counter means what its card says.
            CounterKind::Time | CounterKind::Lore | CounterKind::Bore | CounterKind::Custom(_) => {
                return None;
            }
        })
    }

    /// Damage to `o`: what finishing it is worth, and an eighth of that
    /// when it does not finish it.
    fn damage_object(&self, view: &PlayerView, o: &PublicObject, n: i64) -> i64 {
        let finishes =
            n >= crate::tactics::damage_to_finish(o) && !has(o, KeywordSet::INDESTRUCTIBLE);
        let removal = self.removal(view, o);
        if finishes { removal } else { removal / 8 }
    }

    /// Highest printed `Station` / charge-counter threshold on `o` and whether
    /// any ability continues scaling with or triggering on charge counters past it.
    fn station_counter_ceiling(o: &PublicObject) -> (u16, bool) {
        let mut max_threshold = 0_u16;
        let mut scales_beyond_threshold = false;
        let note_condition = |cond: Option<baylee_cards_dsl::Condition>, acc: &mut u16| {
            if let Some(
                baylee_cards_dsl::Condition::Station(min)
                | baylee_cards_dsl::Condition::CountersOnSelf(CounterKind::Charge, min),
            ) = cond
            {
                *acc = (*acc).max(u16::from(min));
            }
        };
        let scales_with_charge = |effects: &[Effect]| {
            effects.iter().any(|e| {
                matches!(
                    e,
                    Effect::AddMana {
                        amount: Amount::CountersOnSource(CounterKind::Charge),
                        ..
                    }
                )
            })
        };
        for ability in printed_list(o) {
            match ability {
                AbilityDef::Static(s) => {
                    note_condition(s.condition, &mut max_threshold);
                    if let Modifier::AddTypeIfCountersAtLeast {
                        kind: CounterKind::Charge,
                        at_least,
                        ..
                    }
                    | Modifier::AddKeywordIfCountersAtLeast {
                        kind: CounterKind::Charge,
                        at_least,
                        ..
                    } = s.modifier
                    {
                        max_threshold = max_threshold.max(u16::from(at_least));
                    }
                }
                AbilityDef::ActivatedConditional {
                    condition, effects, ..
                } => {
                    note_condition(Some(*condition), &mut max_threshold);
                    scales_beyond_threshold |= scales_with_charge(effects);
                }
                AbilityDef::Activated { effects, .. } => {
                    scales_beyond_threshold |= scales_with_charge(effects);
                }
                AbilityDef::Triggered {
                    trigger, condition, ..
                } => {
                    note_condition(*condition, &mut max_threshold);
                    scales_beyond_threshold |= matches!(
                        trigger,
                        Trigger::CountersPlaced {
                            kind: CounterKind::Charge,
                            ..
                        }
                    );
                }
                AbilityDef::ModalTriggered { condition, .. } => {
                    note_condition(*condition, &mut max_threshold);
                }
                _ => {}
            }
        }
        (max_threshold, scales_beyond_threshold)
    }

    /// Worth of putting `tapped_power` charge counters on `o` via `Station`
    /// (`CR 702.184a`), bounded by the permanent's highest printed striation
    /// threshold (`CR 722.2a`) unless an ability scales with or triggers on
    /// additional charge counters.
    fn station_charge_worth(&self, view: &PlayerView, o: &PublicObject, tapped_power: i64) -> i64 {
        if tapped_power <= 0 {
            return 0;
        }
        if self.hostile(o.controller, view.seat) {
            return -tapped_power * 40;
        }
        let existing: u16 = o
            .counters
            .iter()
            .filter(|entry| entry.kind == baylee_view::CounterKind::Charge)
            .map(|entry| entry.count)
            .fold(0_u16, u16::saturating_add);
        let (max_threshold, scales_beyond_threshold) = Self::station_counter_ceiling(o);
        if max_threshold > 0 && existing >= max_threshold && !scales_beyond_threshold {
            return 0;
        }
        let effective = if max_threshold > 0 && !scales_beyond_threshold {
            tapped_power.min(i64::from(max_threshold - existing))
        } else {
            tapped_power
        };
        let crosses = max_threshold > 0
            && existing < max_threshold
            && i64::from(existing) + tapped_power >= i64::from(max_threshold);
        effective * 80 + if crosses { 120 } else { 0 }
    }

    /// One effect's worth at `aim`.
    #[allow(clippy::too_many_lines)] // the effect vocabulary stays in one auditable table
    fn effect_worth(
        &self,
        view: &PlayerView,
        effect: &Effect,
        evaluation: &mut Evaluation<'_>,
    ) -> Option<i64> {
        let Evaluation { origin, aim, x, .. } = *evaluation;
        let me = view.seat;
        // The target deals its damage even if it survived destruction.
        // Its mana value and the recipient are known before it leaves.
        if let Effect::ForEachTarget {
            effects:
                [
                    Effect::Destroy {
                        target: TargetSpec::Object(_),
                        ..
                    },
                    Effect::EventObjectDealsDamage {
                        amount: Amount::TargetCmc,
                        target: TargetSpec::ThisObject,
                    },
                ],
        } = effect
        {
            let Aim::Object(id) = aim else { return Some(0) };
            let target = view.object(id)?;
            let removed = if has(target, KeywordSet::INDESTRUCTIBLE) {
                0
            } else {
                self.removal(view, target)
            };
            let damage = i64::from(target.mana_value);
            return Some(
                removed
                    + origin
                        .object
                        .filter(|_| damage > 0)
                        .map_or(0, |source| self.damage_object(view, source, damage)),
            );
        }
        if !self
            .profile
            .plays(crate::AIProfile::TOKEN_AND_EXILE_CHOICES)
            && matches!(
                effect,
                Effect::LookAtTopExileFaceDown { .. }
                    | Effect::AddCounterCreatedTokens { .. }
                    | Effect::CreateTokenCopiesOfGraveyard { .. }
            )
        {
            return None;
        }
        if let std::ops::ControlFlow::Break(worth) =
            self.lane_effects_worth(view, effect, evaluation)
        {
            return worth;
        }
        // These need resolution metadata the valuation context does not
        // carry: the original controller/chooser, cast origin, or independent event subjects.
        // Do not turn a nested clause into a concrete value for this seat.
        if matches!(
            effect,
            Effect::MayDoFor { .. }
                | Effect::WhenNextSpellCastThisTurn { .. }
                | Effect::WhenTargetLeavesBattlefieldThisTurn { .. }
                | Effect::WhenSourceLeavesBattlefieldThisTurn { .. }
                | Effect::CreateDelayedObserver { .. }
                | Effect::ReflexiveAbility { .. }
                | Effect::ReflexiveTrigger {
                    targets: Some(_),
                    ..
                }
                | Effect::ReflexiveTrigger {
                    remember: baylee_cards_dsl::TriggerRemember::Source
                        | baylee_cards_dsl::TriggerRemember::FirstTarget
                        | baylee_cards_dsl::TriggerRemember::EachTarget
                        | baylee_cards_dsl::TriggerRemember::EventObject
                        | baylee_cards_dsl::TriggerRemember::EventSubject
                        | baylee_cards_dsl::TriggerRemember::EachCreatedToken
                        | baylee_cards_dsl::TriggerRemember::SacrificedObject
                        | baylee_cards_dsl::TriggerRemember::EachExiledThisWay
                        | baylee_cards_dsl::TriggerRemember::TargetController
                        | baylee_cards_dsl::TriggerRemember::Counting(_),
                    ..
                }
                | Effect::RegisterDelayedTrigger {
                    targets: Some(_),
                    ..
                }
                | Effect::RegisterDelayedTrigger {
                    remember: baylee_cards_dsl::TriggerRemember::Source
                        | baylee_cards_dsl::TriggerRemember::FirstTarget
                        | baylee_cards_dsl::TriggerRemember::EachTarget
                        | baylee_cards_dsl::TriggerRemember::EventObject
                        | baylee_cards_dsl::TriggerRemember::EventSubject
                        | baylee_cards_dsl::TriggerRemember::EachCreatedToken
                        | baylee_cards_dsl::TriggerRemember::SacrificedObject
                        | baylee_cards_dsl::TriggerRemember::EachExiledThisWay
                        | baylee_cards_dsl::TriggerRemember::TargetController
                        | baylee_cards_dsl::TriggerRemember::Counting(_),
                    ..
                }
                | Effect::RegisterDelayedTrigger {
                    when: baylee_cards_dsl::DelayedTriggerWhen::OnTrigger { .. }
                        | baylee_cards_dsl::DelayedTriggerWhen::OnObservation { .. },
                    ..
                }
                | Effect::DestroyAllThenForEachDestroyed { .. }
                | Effect::ForEachCreatureDamagedBySourceThatDiedThisTurn { .. }
                | Effect::ForEachTarget { .. }
                | Effect::WheneverCombatEventThisTurn { .. }
                | Effect::GrantTriggeredIfAbsent { .. }
                | Effect::IfCastFromGraveyard { .. }
        ) {
            return None;
        }
        if let Effect::PlayersChooseMode(choice) = effect {
            return self.faced_worth(view, choice.players, choice, evaluation);
        }
        if let Effect::ForEachPlayer {
            players,
            effects: [Effect::PlayersChooseMode(choice)],
        } = effect
        {
            return self.faced_worth(view, *players, choice, evaluation);
        }
        if let Effect::RepeatEach { domain, effects } = effect {
            return self.repeat_each_worth(view, *domain, effects, evaluation);
        }
        if let Effect::RepeatEachObject {
            zone,
            filter,
            only_found,
            then,
        } = effect
        {
            // "That token gains haste", without an end: no part of a token's
            // value, as the copy effects' own `haste_until_eot` is none.
            if *only_found
                && matches!(
                    then,
                    [Effect::PumpEventObject {
                        power: Amount::Fixed(0),
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::HASTE,
                        duration: Duration::Indefinitely,
                    }]
                )
            {
                return Some(0);
            }
            if matches!(zone, baylee_cards_dsl::ZoneSel::Battlefield) && !*only_found {
                return self.repeat_each_worth(
                    view,
                    baylee_cards_dsl::RepeatDomain::EachMatchingPermanent(filter),
                    then,
                    evaluation,
                );
            }
            // "That token gains haste": what a lasting keyword is worth on an
            // object the sentence before made is part of that sentence's worth.
            if only_grants_lasting_keywords(then) {
                return Some(0);
            }
            return self.effects_worth_in(view, then, evaluation);
        }
        if let Effect::RevealUntilThen {
            count, found, then, ..
        } = effect
        {
            let n = self.count(view, origin, *count, aim, x)?.max(0);
            if n == 0 {
                return Some(0);
            }
            let base = match found {
                baylee_cards_dsl::RevealUntilFound::Hand
                | baylee_cards_dsl::RevealUntilFound::Battlefield { .. } => n.min(3) * 350,
                baylee_cards_dsl::RevealUntilFound::Exile
                | baylee_cards_dsl::RevealUntilFound::ExileLinked => n.min(3) * 200,
                _ => 120,
            };
            let bonus = if then.is_empty() {
                0
            } else {
                let mut sub = *evaluation;
                self.effects_worth_in(view, then, &mut sub)?.max(0) / 2
            };
            return Some(base + bonus);
        }
        if let Effect::RepeatProcess { effects, .. } | Effect::RepeatProcessFor { effects, .. } =
            effect
        {
            return self.effects_worth_in(view, effects, evaluation);
        }
        if let Effect::ChooseCard {
            chooser,
            zone,
            filter,
            min,
            max,
            movement,
            then,
        } = effect
        {
            return self.choose_card_worth(
                view, *chooser, *zone, filter, *min, *max, *movement, then, evaluation,
            );
        }
        if let Effect::ChooseCardEx {
            chooser,
            zone,
            filter,
            min,
            max,
            movement,
            then,
            for_unchosen,
            ..
        } = effect
        {
            let base = self.choose_card_worth(
                view, *chooser, *zone, filter, *min, *max, *movement, then, evaluation,
            )?;
            let extra = if for_unchosen.is_empty() {
                0
            } else {
                let mut sub = *evaluation;
                self.effects_worth_in(view, for_unchosen, &mut sub)
                    .unwrap_or(0)
                    / 2
            };
            return Some(base.saturating_add(extra));
        }
        if let Effect::SeparateIntoTwoPiles {
            pile_chooser,
            zone,
            filter,
            only_found,
            chosen_pile,
            unchosen_pile,
            ..
        } = effect
        {
            if matches!(zone, baylee_cards_dsl::ZoneSel::Battlefield) && !*only_found {
                let target_opponents = match pile_chooser {
                    PlayerRel::You => false,
                    PlayerRel::Chosen | PlayerRel::TargetPlayerOrController => {
                        matches!(aim, Aim::Player(p) if self.hostile(p, view.seat))
                    }
                    _ => true,
                };
                if target_opponents {
                    let count = view
                        .battlefield
                        .iter()
                        .filter(|o| self.hostile(o.controller, view.seat))
                        .count();
                    let _ = filter;
                    return Some(if count >= 2 { 500 } else { 0 });
                }
            }
            let mut sub = *evaluation;
            let chosen_val = self
                .effects_worth_in(view, chosen_pile, &mut sub)
                .unwrap_or(180);
            let unchosen_val = self
                .effects_worth_in(view, unchosen_pile, &mut sub)
                .unwrap_or(0);
            return Some(chosen_val.saturating_add(unchosen_val / 2));
        }
        if let Effect::SeparateFaceDownAndFaceUp { library, count, .. } = effect {
            // About every second card, as [`Effect::PeekAndReveal`] counts
            // one put into the hand.
            let n = self.count(view, origin, *count, aim, x)?.max(0);
            return Some(match library {
                PlayerRel::You => n * 175,
                _ => 0,
            });
        }
        if let Effect::PeekAndReveal {
            library,
            count,
            max_pick,
            picked,
            rest,
            if_picked,
            ..
        } = effect
        {
            let n = self.count(view, origin, *count, aim, x)?.max(0);
            if n == 0 {
                return Some(0);
            }
            let base = match (*max_pick, picked) {
                (0, _) => {
                    if self.profile.card_skill() >= 2 {
                        n * 20
                    } else {
                        0
                    }
                }
                (
                    k,
                    baylee_cards_dsl::PeekPickDest::Hand
                    | baylee_cards_dsl::PeekPickDest::Battlefield { .. },
                ) => i64::from(k.min(3)).min(n) * 350,
                (
                    _,
                    baylee_cards_dsl::PeekPickDest::StayOnTop
                    | baylee_cards_dsl::PeekPickDest::TopOfLibrary,
                ) => 120,
                // As many cards as `LookAtTopExileFaceDown` would take.
                (k, baylee_cards_dsl::PeekPickDest::ExileFaceDown { .. }) => {
                    i64::from(k).min(n).min(3) * 150
                }
                _ => 150,
            };
            let rest_hand_bonus = if matches!(rest, baylee_cards_dsl::PeekRestDest::Hand)
                && matches!(library, baylee_cards_dsl::PlayerRel::You)
            {
                let picked_est = match *max_pick {
                    0 => 0,
                    u8::MAX => (n / 2).min(3),
                    k => i64::from(k).min(n),
                };
                n.saturating_sub(picked_est).clamp(0, 4).saturating_mul(260)
            } else {
                0
            };
            let bonus = if if_picked.is_empty() {
                0
            } else {
                let mut sub = *evaluation;
                self.effects_worth_in(view, if_picked, &mut sub)?.max(0) / 2
            };
            return Some(base.saturating_add(rest_hand_bonus).saturating_add(bonus));
        }
        if let Effect::PickEach { from, picks, .. } = effect {
            let shown = match from {
                baylee_cards_dsl::PickFrom::RevealedTop(count)
                | baylee_cards_dsl::PickFrom::LookedTop { count, .. } => {
                    self.count(view, origin, *count, aim, x)?.max(0)
                }
                baylee_cards_dsl::PickFrom::Zone(_) => i64::try_from(picks.len()).unwrap_or(0),
            };
            // A card for some picks, as often as the kinds are common.
            let kept = i64::try_from(picks.len()).unwrap_or(0).min(shown);
            return Some(kept * 260);
        }
        if let Effect::ChooseNumberEx {
            chooser,
            min,
            max,
            pay_cost,
            then,
            ..
        } = effect
        {
            return self
                .choose_number_ex_worth(view, *chooser, *min, *max, *pay_cost, then, evaluation);
        }
        if let Effect::MoveAttachment {
            attachment,
            recipient_filter,
            must_change_recipient,
            optional,
            then_if_moved,
        } = effect
        {
            return self.move_attachment_worth(
                view,
                *attachment,
                recipient_filter,
                *must_change_recipient,
                *optional,
                then_if_moved,
                evaluation,
            );
        }
        if let Effect::ChooseCardConstrained {
            chooser,
            zone,
            filter,
            min,
            max,
            movement,
            then,
            ..
        } = effect
        {
            return self.choose_card_worth(
                view, *chooser, *zone, filter, *min, *max, *movement, then, evaluation,
            );
        }
        if let Effect::SearchAndReveal { count, .. } = effect {
            // Where they go is priced by what follows the search.
            return Some(i64::from(count.most()).min(4) * 90);
        }
        let finds = match effect {
            Effect::SearchLibraryDistinctNames { count, find, .. } => {
                Some((self.count(view, origin, *count, aim, x)?.clamp(0, 4), *find))
            }
            // Only one of the revealed cards can be kept.
            Effect::RevealTopFind { found, count, .. } => Some((i64::from(*count > 0), found)),
            _ => None,
        };
        if let Some((n, find)) = finds {
            let per_card = match find.dest {
                baylee_cards_dsl::SearchDest::Battlefield => 420,
                baylee_cards_dsl::SearchDest::Hand => 320,
                baylee_cards_dsl::SearchDest::TopOfLibrary => 180,
                baylee_cards_dsl::SearchDest::Graveyard
                | baylee_cards_dsl::SearchDest::Exile
                | baylee_cards_dsl::SearchDest::ExileFaceDown => 80,
            };
            return Some(n.saturating_mul(per_card));
        }
        if let Effect::PutOntoBattlefieldAttached { .. } = effect {
            return Some(400);
        }
        if let Effect::CreateTokenAttached { amount, .. } = effect {
            let n = self.count(view, origin, *amount, aim, x)?.max(0);
            evaluation.created_tokens = evaluation.created_tokens.saturating_add(n);
            return Some(n.saturating_mul(320));
        }
        if let Effect::PutOntoBattlefieldAttacking { .. } = effect {
            return Some(450);
        }
        // Lane "triggers2": whom an attacker attacks is worth nothing by
        // itself; one more attacker is worth its attack.
        if let Effect::AttacksWhom { .. } = effect {
            return Some(0);
        }
        if let Effect::JoinAttack(_) = effect {
            return Some(100);
        }
        // One more blocker, for the creature that attacks anyway.
        if let Effect::JoinBlock { .. } = effect {
            return Some(120);
        }
        if let Effect::AttachChosen { max, .. } = effect {
            let n = self.count(view, origin, *max, aim, x)?.clamp(0, 4);
            return Some(n.saturating_mul(220));
        }
        if let Effect::DiscardDefined { cards } = effect {
            let hostile_target = matches!(
                cards,
                baylee_cards_dsl::DefinedObjects::Spec(baylee_cards_dsl::TargetSpec::Player(
                    PlayerRel::Opponent | PlayerRel::EachOpponent
                ))
            );
            return Some(if hostile_target { 240 } else { -120 });
        }
        let (then, otherwise) = effect.branches();
        if !then.is_empty() || !otherwise.is_empty() {
            let (mut yes, mut no) = (*evaluation, *evaluation);
            let then = self.effects_worth_in(view, then, &mut yes)?;
            let otherwise = self.effects_worth_in(view, otherwise, &mut no)?;
            evaluation.created_tokens = match effect {
                Effect::Sequence(_) | Effect::EntersWith { .. } => yes.created_tokens,
                Effect::MayDo { .. } | Effect::MayDoOnceEachTurn { .. } => {
                    if then > 0 {
                        yes.created_tokens
                    } else {
                        evaluation.created_tokens
                    }
                }
                _ => i64::midpoint(yes.created_tokens, no.created_tokens),
            };
            return Some(match effect {
                Effect::Sequence(_) | Effect::EntersWith { .. } => then,
                // This seat's own "may": taken when it helps.
                Effect::MayDo { .. } | Effect::MayDoOnceEachTurn { .. } => then.max(0),
                Effect::MayDoElse { .. } => then.max(otherwise),
                Effect::FlipCoins {
                    count,
                    stop_on_loss,
                    ..
                } => {
                    let n = self.count(view, origin, *count, aim, x)?.max(0);
                    if n == 0 {
                        0
                    } else {
                        let shift = u32::try_from(n.min(16)).unwrap_or(16);
                        let all_bonus = otherwise >> shift;
                        let wins_ev = if *stop_on_loss {
                            then - (then >> shift)
                        } else {
                            n.saturating_mul(then) / 2
                        };
                        wins_ev.saturating_add(all_bonus)
                    }
                }
                Effect::FlipUntilLose { max_flips, .. } => {
                    let wins_ev = match max_flips {
                        Some(0) => 0,
                        Some(m) => {
                            let shift = u32::from((*m).min(16));
                            then - (then >> shift)
                        }
                        None => then,
                    };
                    wins_ev.saturating_add(otherwise)
                }
                Effect::IfDieRollInRange { min, max, .. } => {
                    if let Some((low, high)) = evaluation.die_range
                        && high >= low
                    {
                        let span = high - low + 1;
                        let lo = low.max(i64::from(*min));
                        let hi = high.min(i64::from(*max));
                        let hits = (hi - lo + 1).max(0);
                        (hits.saturating_mul(then) + (span - hits).saturating_mul(otherwise)) / span
                    } else {
                        i64::midpoint(then, otherwise)
                    }
                }
                Effect::RevealFromHand { min, .. } => {
                    if *min == 0 {
                        then.max(0) / 2
                    } else {
                        then
                    }
                }
                // A condition, or somebody else's choice: either may happen.
                _ => i64::midpoint(then, otherwise),
            });
        }
        // What "it" is: the target when there is one, the source when the
        // ability targets nothing (the engine's `this_to_affect`), and
        // nothing at all for an "up to one" left empty.
        let subject = match aim {
            Aim::Object(id) => view.object(id),
            Aim::Source => evaluation
                .event_object
                .and_then(|id| view.object(id))
                .or(origin.object),
            Aim::Nothing | Aim::Player(_) => evaluation.event_object.and_then(|id| view.object(id)),
        };
        let eff_aim = match (aim, evaluation.event_player) {
            (Aim::Source | Aim::Nothing, Some(p)) => Aim::Player(p),
            _ => aim,
        };
        let players_for = |rel: PlayerRel| -> Option<Vec<PlayerId>> {
            if matches!(rel, PlayerRel::EventPlayer | PlayerRel::DamagedPlayer)
                && let Some(p) = evaluation.event_player
            {
                return Some(vec![p]);
            }
            self.players(view, rel, eff_aim)
        };
        let (eval_chosen, eval_energy) = (evaluation.chosen_number, evaluation.energy_gained);
        let count = |amount: Amount| {
            self.count_with_chosen(view, origin, amount, aim, x, eval_chosen, eval_energy)
        };
        let on_board = |filter: &Filter| -> Option<Vec<&PublicObject>> {
            view.battlefield.iter().try_fold(Vec::new(), |mut all, o| {
                if self.filter_matches(filter, view, o, ZoneRef::Battlefield, Some(origin.id))? {
                    all.push(o);
                }
                Some(all)
            })
        };
        // "Each creature target player controls": of the player this aims at.
        let on_their_board = |filter: &Filter| match (filter, aim) {
            (Filter::And([base, Filter::ControlledBy(PlayerRel::Chosen)]), Aim::Player(player)) => {
                let mut all = on_board(base)?;
                all.retain(|o| o.controller == player);
                Some(all)
            }
            _ => on_board(filter),
        };
        let hostile_subject = subject.is_some_and(|o| self.hostile(o.controller, me));
        Some(match effect {
            Effect::DrawCards { amount } => self.draw_worth(view, me, count(*amount)?),
            Effect::DrawThenDiscardDrawn { draw, discard } => {
                let drawn = count(*draw)?.max(0);
                // All draws still risk decking and fire draw triggers. Only
                // cards drawn by this instruction can pay its discard.
                self.draw_worth(view, me, drawn) - drawn.min(i64::from(*discard)) * CARD
            }
            Effect::DrawCardsFor { amount, who } => {
                let n = count(*amount)?;
                players_for(*who)?
                    .into_iter()
                    .map(|p| self.draw_worth(view, p, n))
                    .sum()
            }
            // The card is kept only when it fits, which a hidden library
            // cannot say: half a draw, the even odds.
            Effect::DrawRevealDiscardUnless { .. } => self.draw_worth(view, me, 1) / 2,
            Effect::PutFromHandOnTop { count } => -i64::from(*count) * 250,
            // A step gone is a draw not made or a board that stays tapped.
            Effect::SkipNext { player, part } => {
                let tapped = |p: PlayerId| {
                    view.battlefield
                        .iter()
                        .filter(|o| o.controller == p && o.status.contains(ObjectStatus::TAPPED))
                        .count() as i64
                };
                -players_for(*player)?
                    .into_iter()
                    .map(|p| {
                        let lost = match part {
                            baylee_cards_dsl::SkippedPart::UntapStep => 60 + 40 * tapped(p),
                            baylee_cards_dsl::SkippedPart::DrawStep => CARD,
                            baylee_cards_dsl::SkippedPart::CombatPhasesOfNextTurn
                            | baylee_cards_dsl::SkippedPart::CombatPhaseThisTurn => 100,
                        };
                        if self.hostile(p, me) { -lost } else { lost }
                    })
                    .sum::<i64>()
            }
            Effect::TargetPlayersExchangeLifeTotals => {
                let playing: Vec<_> = view
                    .seats
                    .iter()
                    .filter(|seat| !seat.has_lost())
                    .map(|seat| seat.player)
                    .collect();
                self.best_life_exchange(view, &playing)?.0
            }
            Effect::PreventDamageDivided { amount } => {
                let total = match amount {
                    baylee_cards_dsl::DivisionAmount::Counted(amount) => {
                        u32::try_from(count(**amount)?).unwrap_or(0)
                    }
                    announced => announced.total(x).unwrap_or(0),
                };
                self.divided_prevention_worth(view, total)
            }
            Effect::GainLife { amount } => count(*amount)? * life_price(view, me),
            Effect::GainLifeFor { amount, who } => {
                let n = count(*amount)?;
                players_for(*who)?
                    .into_iter()
                    .map(|p| {
                        let gain = n * life_price(view, p);
                        if self.hostile(p, me) { -gain } else { gain }
                    })
                    .sum()
            }
            Effect::LoseLife { amount, target } => {
                let n = count(*amount)?;
                players_for(*target)?
                    .into_iter()
                    .map(|p| {
                        let loss = hurt(view, p, n);
                        if self.hostile(p, me) { loss } else { -loss }
                    })
                    .sum()
            }
            // Keeping or binning what is looked at needs a seat that reads
            // cards; one that does not keeps everything, which changes
            // nothing.
            Effect::Scry { amount }
            | Effect::Surveil { amount }
            | Effect::ScryFor { amount, .. } => {
                if self.profile.card_skill() >= 2 {
                    count(*amount)? * 40
                } else {
                    0
                }
            }
            Effect::ReorderTopLibrary { count } => {
                if self.profile.card_skill() >= 2 {
                    i64::from(*count) * 20
                } else {
                    0
                }
            }
            Effect::CreateToken { token } => {
                evaluation.created_tokens = evaluation.created_tokens.saturating_add(1);
                token_worth(token)
            }
            Effect::CreateTokenN { token, amount }
            | Effect::CreateTokenModified { token, amount, .. }
            | Effect::CreateTokenAttacking { token, amount, .. } => {
                let n = count(*amount)?;
                evaluation.created_tokens = evaluation.created_tokens.saturating_add(n.max(0));
                n * token_worth(token)
            }
            Effect::CreateTokenSized {
                token,
                amount,
                power,
                toughness,
                who,
                cleanup,
                ..
            } => {
                let n = count(*amount)?.max(0);
                let p = count(*power)?.max(0);
                let t = count(*toughness)?.max(0);
                let recipients = self.players(view, *who, aim)?;
                if t == 0 && token.types.contains(TypeSet::CREATURE) {
                    0
                } else {
                    let body = p * 110 + t * 30;
                    let mut one = 150 + body.max(if token.abilities.is_empty() { 0 } else { 100 });
                    if !matches!(cleanup, baylee_cards_dsl::CopyCleanup::None) {
                        one /= 2;
                    }
                    let mut total = 0_i64;
                    for recipient in recipients {
                        if recipient == me {
                            evaluation.created_tokens = evaluation.created_tokens.saturating_add(n);
                        }
                        let val = n.saturating_mul(one);
                        total = total.saturating_add(if self.hostile(recipient, me) {
                            -val
                        } else {
                            val
                        });
                    }
                    total
                }
            }
            Effect::AddCounterCreatedTokens { kind, amount } => {
                tokens::counter_bonus(*kind, count(*amount)?, evaluation.created_tokens)?
            }
            Effect::CreateTokenCopiesOfGraveyard {
                player,
                filter,
                mods,
            } => {
                let (worth, made) =
                    tokens::graveyard_copies(self, view, origin, aim, *player, filter, mods)?;
                evaluation.created_tokens = evaluation.created_tokens.saturating_add(made);
                worth
            }
            Effect::CreateTokenCopy {
                target,
                controller,
                amount,
                mods,
                cleanup,
                ..
            } => {
                let n = count(*amount)?.max(0);
                let recipients = self.players(view, *controller, aim)?;
                let orig = match target {
                    TargetSpec::ThisObject => origin.object?,
                    _ => subject?,
                };
                let ephemeral = !matches!(cleanup, baylee_cards_dsl::CopyCleanup::None);
                let per_player = tokens::single_copy_worth(self, view, orig, n, mods, ephemeral)?;
                let mut total = 0_i64;
                for p in recipients {
                    if p == me {
                        evaluation.created_tokens = evaluation.created_tokens.saturating_add(n);
                    }
                    total = total.saturating_add(if self.hostile(p, me) {
                        -per_player
                    } else {
                        per_player
                    });
                }
                total
            }
            // What died is not on the view any more; a creature is made.
            Effect::CreateTokenCopyOfDeparted { amount, .. } => {
                let n = count(*amount)?.max(0);
                evaluation.created_tokens = evaluation.created_tokens.saturating_add(n);
                n.saturating_mul(200)
            }
            Effect::ChooseAndCreateTokenCopy {
                filter,
                amount,
                mods,
                cleanup,
                ..
            } => {
                let n = count(*amount)?.max(0);
                let ephemeral = !matches!(cleanup, baylee_cards_dsl::CopyCleanup::None);
                let best = on_board(filter)?
                    .into_iter()
                    .filter_map(|orig| {
                        tokens::single_copy_worth(self, view, orig, n, mods, ephemeral)
                    })
                    .max()
                    .unwrap_or(0);
                if best > 0 {
                    evaluation.created_tokens = evaluation.created_tokens.saturating_add(n);
                }
                best
            }
            Effect::Myriad => {
                let orig = origin.object?;
                let extra = i64::try_from(
                    view.seats
                        .iter()
                        .filter(|s| s.loss.is_none() && self.hostile(s.player, me))
                        .count()
                        .saturating_sub(1),
                )
                .unwrap_or(0);
                let worth = tokens::single_copy_worth(self, view, orig, extra, &[], true)?;
                if worth > 0 {
                    evaluation.created_tokens = evaluation.created_tokens.saturating_add(extra);
                }
                worth
            }
            Effect::PutNinjutsuOntoBattlefield => {
                let pre_damage = view.phase == Phase::Combat
                    && matches!(view.step, Step::DeclareBlockers | Step::CombatDamageFirst);
                if let Some(o) = origin.object {
                    let hit = if pre_damage {
                        i64::from(o.power.unwrap_or(0).max(0)) * 30
                    } else {
                        0
                    };
                    Self::permanent_worth(view, o) + self.etb_worth(view, o) + hit
                } else {
                    let held = baylee_client_core::decision::known_cards(view)
                        .find(|c| c.id == origin.id)?;
                    let def = baylee_cards::by_index(held.card.index)?;
                    let face = def.faces.get(usize::from(held.card.face))?;
                    let p = i64::from(face.power.unwrap_or(0).max(0));
                    let t = i64::from(face.toughness.unwrap_or(0).max(0));
                    let mv = i64::from(face.mana_cost.cmc());
                    let kw = i64::from(face.keywords.union(def.keywords).bits().count_ones()) * 30;
                    let hit = if pre_damage { p * 30 } else { 0 };
                    100 + p * 60 + t * 25 + mv * 20 + kw + hit
                }
            }
            Effect::ExertSource => {
                let o = origin.object?;
                if creature(o) {
                    -(30 + i64::from(o.power.unwrap_or(0).max(0)) * 15
                        + i64::from(o.toughness.unwrap_or(0).max(0)) * 10)
                } else if makes_mana(o) {
                    -Self::mana_price(view)
                } else {
                    0
                }
            }
            Effect::RollDice {
                count: dice,
                sides,
                modifier,
            } => {
                let d = count(*dice)?.max(0);
                if d > 0 && *sides > 0 {
                    let mod_i64 = i64::from(*modifier);
                    let low = (d + mod_i64).max(0);
                    let high = (d * i64::from(*sides) + mod_i64).max(low);
                    evaluation.die_range = Some((low, high));
                }
                0
            }
            Effect::RollDiceEx {
                count: dice,
                sides,
                add_modifier,
                sub_modifier,
                mode,
            } => {
                let d = count(*dice)?.max(0);
                let add_m = count(*add_modifier).unwrap_or(0).max(0);
                let sub_m = count(*sub_modifier).unwrap_or(0).max(0);
                if d > 0 && *sides > 0 {
                    let net = add_m - sub_m;
                    let faces = i64::from(*sides);
                    let (base_lo, base_hi) = match mode {
                        baylee_cards_dsl::DiceRollMode::Sum => (d, d * faces),
                        baylee_cards_dsl::DiceRollMode::Highest => (1, faces),
                        baylee_cards_dsl::DiceRollMode::Difference => {
                            if d <= 1 {
                                (0, 0)
                            } else {
                                (0, faces - 1)
                            }
                        }
                    };
                    let low = (base_lo + net).max(0);
                    let high = (base_hi + net).max(low);
                    evaluation.die_range = Some((low, high));
                }
                0
            }
            Effect::Amass { amount, .. } => 150 + count(*amount)? * 110,
            Effect::Empower { amount, .. } => 160 + count(*amount)? * 110,
            Effect::EmpowerJace { amount, .. } => 160 + i64::from(*amount) * 110,
            Effect::Bolster(amount) => {
                if view.battlefield_of(me).any(creature) {
                    count(*amount)?.max(0) * 100
                } else {
                    0
                }
            }
            Effect::BecomeRenowned(n) => i64::from(*n) * 110 + 40,
            Effect::Incubate { who, count: n } => {
                let counters = count(*n)?.max(0);
                let per_player = 60 + counters * 95;
                let mut total = 0_i64;
                for p in self.players(view, *who, aim)? {
                    total = total.saturating_add(if self.hostile(p, me) {
                        -per_player
                    } else {
                        per_player
                    });
                }
                total
            }
            Effect::TransformSource => {
                let src = origin.object?;
                if src.token != Some(baylee_cards::tokens::INCUBATOR_TOKEN_ID) {
                    return None;
                }
                let p1p1 = src
                    .counters
                    .iter()
                    .find_map(|c| {
                        matches!(
                            c.kind,
                            baylee_view::CounterKind::Plus {
                                power: 1,
                                toughness: 1,
                            }
                        )
                        .then_some(i64::from(c.count))
                    })
                    .unwrap_or(0);
                if p1p1 > 0 { p1p1 * 110 + 60 } else { -200 }
            }
            Effect::Exploit => 60,
            Effect::Monstrosity(_) if self.carries(origin, PermanentMark::Monstrous) => 0,
            Effect::Monstrosity(amount) => count(*amount)?.max(0) * 110 + 40,
            Effect::HarnessSource if self.carries(origin, PermanentMark::Harnessed) => 0,
            Effect::SolveSource if self.carries(origin, PermanentMark::Solved) => 0,
            Effect::RingTemptsYou | Effect::SolveSource | Effect::HarnessSource => 180,
            Effect::PrepareAll(filter) => self.prepare_worth(view, filter, origin),
            Effect::Firebend(amount) => count(*amount)?.max(0) * 45,
            Effect::Suspect { .. } => subject.map_or(40, |o| {
                if self.hostile(o.controller, me) {
                    80
                } else {
                    40
                }
            }),
            Effect::Unsuspect { .. } => subject.map_or(30, |o| {
                if !self.hostile(o.controller, me) && o.suspected {
                    60
                } else {
                    20
                }
            }),
            Effect::Mobilize(amount) => count(*amount)?.max(0) * 95,
            Effect::Detain { .. } => subject.map_or(120, |o| {
                if self.hostile(o.controller, me) {
                    150
                } else {
                    -150
                }
            }),
            Effect::DetainFilter { filter } => {
                let mut total = 0_i64;
                for perm in &view.battlefield {
                    if self.filter_matches(
                        filter,
                        view,
                        perm,
                        ZoneRef::Battlefield,
                        Some(origin.id),
                    ) == Some(true)
                    {
                        total += if self.hostile(perm.controller, me) {
                            140
                        } else {
                            -140
                        };
                    }
                }
                total
            }
            Effect::ReturnCraftedTransformed
            | Effect::SearchLibrary { .. }
            | Effect::SearchLibraryEach { .. }
            | Effect::SearchLibraryUpTo { .. }
            | Effect::WishToHand { .. }
            | Effect::WishFromOutside { .. }
            | Effect::RevealTwoFromOutside { .. }
            | Effect::Learn
            | Effect::LookAtTopPick { .. }
            | Effect::LookAtTopPickThenReorder { .. }
            | Effect::RevealTopAndSort { .. }
            | Effect::LookAtTopMayPut { .. } => 350,
            Effect::LookAtTopExileFaceDown { count, cast_types } => {
                tokens::exile_selection(view, *count, *cast_types)
            }
            Effect::ExileTopWithPermission {
                count: cards,
                permission,
                ..
            }
            | Effect::ExileTopFaceDown {
                count: cards,
                permission,
                ..
            } => {
                let n = count(*cards)?.max(0);
                let per_card = if permission.free { 260 } else { 180 };
                n.saturating_mul(per_card)
            }
            Effect::ExileWithPermission { permission, .. } => {
                let raw_bonus = if permission.free { 240 } else { 140 };
                subject.map_or(raw_bonus, |o| {
                    let base = if self.hostile(o.controller, me) {
                        Self::permanent_worth(view, o).max(120)
                    } else {
                        -Self::permanent_worth(view, o)
                    };
                    let grant_bonus = match permission.caster {
                        PlayerRel::OwnerOfTarget | PlayerRel::OwnerOfEvent => {
                            if self.hostile(o.owner, me) {
                                -(raw_bonus / 2)
                            } else {
                                raw_bonus
                            }
                        }
                        PlayerRel::You => raw_bonus,
                        _ => 0,
                    };
                    base.saturating_add(grant_bonus)
                })
            }
            Effect::GrantLinkedExilePermission { permission } => {
                let per_card = if permission.free { 220 } else { 130 };
                origin.object.map_or(per_card, |o| {
                    i64::try_from(o.linked_exile.len()).unwrap_or(1) * per_card
                })
            }
            Effect::ManifestTop { who, count: cards } => {
                let n = count(*cards)?.max(0);
                if self
                    .players(view, *who, aim)?
                    .iter()
                    .any(|p| !self.hostile(*p, me))
                {
                    n.saturating_mul(220)
                } else {
                    -n.saturating_mul(220)
                }
            }
            Effect::ManifestDread => 260,
            Effect::AwakenLand { count } => i64::from(*count) * 140 + 180,
            Effect::Cipher => 200,
            Effect::CipherCastEncoded => 280,
            Effect::Champion { .. } => -120,
            // The granted ability is a free spell for every hit, if there are hits.
            Effect::ReturnChampioned | Effect::GrantAboutRemembered { .. } => 150,
            Effect::SoulbondPair { .. } => 80,
            Effect::TurnFaceUp { .. } => subject.map_or(80, |o| {
                if self.hostile(o.controller, me) {
                    -80
                } else {
                    120
                }
            }),
            Effect::Plot { .. } => {
                subject.map_or(120, |o| if self.hostile(o.owner, me) { 150 } else { 180 })
            }
            Effect::PlotTop { who, count: cards } => {
                let n = count(*cards)?.max(0);
                if self
                    .players(view, *who, aim)?
                    .iter()
                    .any(|p| !self.hostile(*p, me))
                {
                    n.saturating_mul(200)
                } else {
                    -n.saturating_mul(200)
                }
            }
            Effect::Backup {
                count: counters,
                keywords,
                grant_abilities,
            } => {
                let base = i64::from(*counters).saturating_mul(120)
                    + i64::from(!keywords.is_empty()) * 80
                    + i64::try_from(grant_abilities.len()).unwrap_or(0) * 60;
                subject.map_or(base, |o| {
                    if self.hostile(o.controller, me) {
                        -base
                    } else {
                        base
                    }
                })
            }
            Effect::ExtraTurnWithEndStep { effects }
            | Effect::ExtraTurnWith {
                end_step: effects, ..
            } if effects.contains(&Effect::LoseGame) => -10_000,
            Effect::TakeExtraTurn
            | Effect::ExtraTurnWithEndStep { .. }
            | Effect::ExtraTurnWith { .. } => 10_000,
            Effect::TakeInitiative(who) => self
                .players(view, *who, aim)?
                .iter()
                .map(|&p| if self.hostile(p, me) { -600 } else { 600 })
                .sum(),
            Effect::VentureIntoUndercity => 550,
            Effect::DungeonThroneOfTheDeadThree => 750,
            Effect::DeliverGift(kind) => match kind {
                baylee_cards_dsl::GiftKind::Food => -100,
                baylee_cards_dsl::GiftKind::TappedFish => -110,
                baylee_cards_dsl::GiftKind::Treasure => -150,
                baylee_cards_dsl::GiftKind::Card => -220,
                baylee_cards_dsl::GiftKind::Octopus => -750,
                baylee_cards_dsl::GiftKind::ExtraTurn => -10_000,
            },
            Effect::ExileLibraryAndShuffleHand { player } => {
                if self
                    .players(view, *player, aim)?
                    .iter()
                    .any(|p| self.hostile(*p, me))
                {
                    10_000
                } else {
                    -10_000
                }
            }
            Effect::CreateEmblem { .. } | Effect::Paradigm => 1_000,
            Effect::DestroyLandsWithoutCreatureRegeneration => view.battlefield.iter()
                .filter(|o| o.types.contains(TypeSet::LAND) && !has(o, KeywordSet::INDESTRUCTIBLE))
                .map(|o|self.removal(view,o)).sum(),
            Effect::CreaturesDontUntapDuringTargetPlayersNextUntap
            | Effect::TargetPlayersCreaturesDontUntapNextUntap => {
                let Aim::Player(player) = aim else { return Some(0) };
                view.battlefield.iter().filter(|o|o.controller == player && creature(o)
                    && o.status.contains(ObjectStatus::TAPPED))
                    .map(|o| -self.untap_worth(view,o)).sum()
            }
            Effect::DestroyTargetedAbilitySource => {
                let source = subject.and_then(|ability| match ability.stack_item {
                    Some(baylee_view::StackItem::Ability { source, .. }) =>
                        view.battlefield.iter().find(|object| object.id == source),
                    _ => None,
                });
                source.filter(|o| !has(o, KeywordSet::INDESTRUCTIBLE))
                    .map_or(0, |o| self.removal(view, o))
            }
            Effect::Destroy { target, .. } => {
                let object = if matches!(target, TargetSpec::ThisObject) {
                    origin.object
                } else {
                    subject
                };
                object.map_or(0, |o| {
                    if has(o, KeywordSet::INDESTRUCTIBLE) {
                        0
                    } else {
                        self.removal(view, o)
                    }
                })
            }
            Effect::DestroyOthersNamedLike { .. } => subject.map_or(0, |target| {
                view.battlefield
                    .iter()
                    .filter(|o| {
                        o.id != target.id
                            && o.name == target.name
                            && !has(o, KeywordSet::INDESTRUCTIBLE)
                    })
                    .map(|o| self.removal(view, o))
                    .sum()
            }),
            Effect::Exile { .. }
            | Effect::ExileTargetsWithCounters { .. }
            | Effect::ExileTargetsWithSource => subject.map_or(0, |o| {
                if view.battlefield.iter().any(|b| b.id == o.id) {
                    self.removal(view, o)
                } else if self.hostile(o.owner, me) {
                    30
                } else {
                    -30
                }
            }),
            Effect::PutTargetOnBottomOfLibrary => subject.map_or(0, |o| self.removal(view, o)),
            // The owner draws it again next turn at the soonest.
            Effect::ReturnToHand { .. } | Effect::OwnerPutsSecondFromTopOrBottom { .. } => {
                subject.map_or(0, |o| self.bounce(view, o))
            }
            Effect::PhaseOut { target } => {
                let target_obj = match target {
                    Some(_) => subject?,
                    None => origin.object?,
                };
                self.phase_out_worth(view, target_obj)
            }
            Effect::PhaseOutFilter(filter) => {
                let matched = on_their_board(filter)?;
                if matched.is_empty() && origin.object.is_none() {
                    return None;
                }
                matched
                    .into_iter()
                    .map(|o| self.phase_out_worth(view, o))
                    .sum()
            }
            Effect::PhaseOutUntilSourceLeaves { .. } => {
                let target_obj = subject?;
                self.removal(view, target_obj)
            }
            Effect::Blink { .. } | Effect::ExileAndReturnAtEndStep => {
                subject.map_or(0, |o| self.blink(view, o))
            }
            // Back from a graveyard under this seat's control: the body and
            // what it does on the way in.
            Effect::RememberTargetsThen {
                then: [Effect::ChooseCardEx {
                    zone: baylee_cards_dsl::ChooseZone::Remembered,
                    movement: baylee_cards_dsl::ChooseMove::Battlefield { .. },
                    chooser: PlayerRel::You,
                    ..
                }],
            } => subject.map_or(0, |o| Self::permanent_worth(view, o) + self.etb_worth(view, o)),
            Effect::GraveyardToBattlefield { owner_control, .. }
            | Effect::GraveyardToBattlefieldModified { owner_control, .. } => {
                subject.map_or(0, |o| {
                    let worth = Self::permanent_worth(view, o) + self.etb_worth(view, o);
                    if *owner_control && self.hostile(o.owner, me) {
                        -worth
                    } else {
                        worth
                    }
                })
            }
            Effect::MoveAndModify {
                subject: move_subject,
                blink,
                owner_control,
                ..
            } => match (move_subject, blink) {
                (baylee_cards_dsl::MoveSubject::Target(TargetSpec::ThisObject), true) => {
                    origin.object.map_or(0, |o| self.blink(view, o))
                }
                (
                    baylee_cards_dsl::MoveSubject::Target(_)
                    | baylee_cards_dsl::MoveSubject::EventObjectWhereItWent,
                    true,
                ) => subject.map_or(0, |o| self.blink(view, o)),
                (baylee_cards_dsl::MoveSubject::AllInZone { .. }, true) => 250,
                (baylee_cards_dsl::MoveSubject::Target(TargetSpec::ThisObject), false) => origin
                    .object
                    .map_or(200, |o| Self::permanent_worth(view, o)),
                (
                    baylee_cards_dsl::MoveSubject::Target(_)
                    | baylee_cards_dsl::MoveSubject::EventObjectWhereItWent,
                    false,
                ) => subject.map_or(250, |o| {
                    let worth = Self::permanent_worth(view, o) + self.etb_worth(view, o);
                    if *owner_control && self.hostile(o.owner, me) {
                        -worth
                    } else {
                        worth
                    }
                }),
                (baylee_cards_dsl::MoveSubject::AllInZone { .. }, false) => 450,
                (baylee_cards_dsl::MoveSubject::SourceAndTargets(_), _) => {
                    let one = |o: Option<&PublicObject>| {
                        o.map_or(200, |o| Self::permanent_worth(view, o))
                    };
                    one(origin.object) + one(subject)
                }
            },
            Effect::GraveyardToHand { .. } => {
                subject.map_or(0, |o| if self.hostile(o.owner, me) { -350 } else { 350 })
            }
            Effect::PlayRemembered { grant, limit, .. } => play_remembered::worth(grant, *limit),
            Effect::Play {
                source: baylee_cards_dsl::PlaySource::ExiledForCost,
                count,
                ..
            } => price_copies::worth(view, *count),
            // A permanent goes away; a card comes back to be drawn again.
            Effect::PutInLibrary {
                card: TargetSpec::Object(_) | TargetSpec::EventObject,
                departed: false,
                ..
            } => subject.map_or(0, |o| self.removal(view, o)),
            Effect::PutInLibrary { .. } => {
                subject.map_or(100, |o| if self.hostile(o.owner, me) { -100 } else { 100 })
            }
            // The other copies of a card, wherever they are.
            Effect::ExileNamed { whose, .. } => {
                self.players(view, *whose, aim).map_or(100, |players| {
                    players
                        .into_iter()
                        .map(|p| if self.hostile(p, me) { 150 } else { -150 })
                        .sum()
                })
            }
            // Its owner casts it for nothing some turns later.
            Effect::GainSuspend { .. } => {
                subject.map_or(200, |o| if self.hostile(o.owner, me) { -200 } else { 200 })
            }
            Effect::AttachSelf { .. } => subject.map_or(0, |c| self.attach(view, origin, c)),
            Effect::UntapTarget => subject.map_or(0, |o| self.untap_worth(view, o)),
            Effect::MustBlockSourceIfAbleThisCombat
            | Effect::MustBlockIfAble {
                attacker: baylee_cards_dsl::TargetSpec::ThisObject,
                ..
            } => match (origin.object, subject) {
                (Some(attacker), Some(blocker)) => {
                    Self::provoke_worth(view, attacker, blocker, hostile_subject)
                }
                _ => -50,
            },
            Effect::Goad { target } => {
                let object = if matches!(target, TargetSpec::ThisObject) {
                    origin.object
                } else {
                    subject
                };
                object.map_or(0, |o| self.goad_worth(view, o))
            }
            Effect::GoadAll {
                filter,
                controlled_by,
            } => on_board(filter)?
                .into_iter()
                .filter(|o| match controlled_by {
                    Some(baylee_cards_dsl::PlayerRel::You) => o.controller == me,
                    Some(baylee_cards_dsl::PlayerRel::Opponent) => self.hostile(o.controller, me),
                    _ => true,
                })
                .map(|o| self.goad_worth(view, o))
                .sum(),
            Effect::UntapSelf => origin.object.map_or(0, |o| self.untap_worth(view, o)),
            // A shield is useful in a lethal combat exchange; it is not a
            // permanent upgrade to buy repeatedly on an idle board.
            Effect::Regenerate { target } => {
                let object = if matches!(target, TargetSpec::ThisObject) {
                    origin.object
                } else {
                    subject
                };
                object.map_or(0, |o| self.regeneration_worth(view, o))
            }
            Effect::RegenerateAll { filter } => on_board(filter)?
                .into_iter()
                .map(|o| self.regeneration_worth(view, o))
                .sum(),
            Effect::TapTarget => subject.map_or(0, |o| {
                if o.status.contains(ObjectStatus::TAPPED) || !creature(o) {
                    0
                } else if hostile_subject {
                    30 + i64::from(o.power.unwrap_or(0).max(0)) * 30
                } else {
                    -(30 + i64::from(o.power.unwrap_or(0).max(0)) * 30)
                }
            }),
            Effect::CreateContinuousEffect {
                filter,
                modifier,
                duration,
                ..
            }
            | Effect::AddGlobalTempModifier {
                filter,
                modifier,
                duration,
            } => {
                if *duration == Duration::UntilNextMatchingSpell {
                    return self.next_spell_worth(view, filter, modifier);
                }
                let objects: Vec<&PublicObject> = if matches!(filter, Filter::This) {
                    subject.into_iter().collect()
                } else {
                    on_board(filter)?
                };
                self.modifier_worth(view, origin, &objects, modifier, *duration)?
            }
            Effect::AddTempModifier {
                target,
                modifier,
                duration,
            } => {
                let targeted_player = match target {
                    TargetSpec::Player(rel) => self.players(view, *rel, aim),
                    TargetSpec::AnyPlayer
                    | TargetSpec::AnyOpponent
                    | TargetSpec::PlayerWhoAttackedThisTurn
                    | TargetSpec::ActiveOpponent
                    | TargetSpec::AnyTeammate
                    | TargetSpec::OpponentWithMoreThanActivePlayer(_)
                    | TargetSpec::OpponentWithMoreThanPlayer(..) => match aim {
                        Aim::Player(p) => Some(vec![p]),
                        _ => Some(Vec::new()),
                    },
                    _ => None,
                };
                if let Some(players) = targeted_player {
                    self.player_modifier_worth(view, &players, modifier)?
                } else {
                    let object = if matches!(target, TargetSpec::ThisObject) {
                        origin.object
                    } else {
                        subject
                    };
                    let objects: Vec<&PublicObject> = object.into_iter().collect();
                    self.modifier_worth(view, origin, &objects, modifier, *duration)?
                }
            }
            Effect::PreventNextDamageWithThen { recipients, .. }
            | Effect::PreventNextAmountWithThen {
                target: recipients, ..
            } => match recipients {
                TargetSpec::ThisObject => origin.object.map_or(0, |o| self.prevent(view, o, false)),
                TargetSpec::Object(_) | TargetSpec::AnyTarget => {
                    subject.map_or(0, |o| self.prevent(view, o, false))
                }
                _ => 0,
            },
            Effect::GainControlEx {
                target,
                to,
                duration,
                untap,
                haste_until_eot,
            } => {
                let object = if matches!(target, TargetSpec::ThisObject) {
                    origin.object
                } else {
                    subject
                };
                let objects: Vec<&PublicObject> = object.into_iter().collect();
                self.gain_control_worth(
                    view,
                    &objects,
                    *to,
                    aim,
                    *duration,
                    *untap,
                    *haste_until_eot,
                )?
            }
            Effect::GainControlAllEx {
                filter,
                to,
                duration,
                untap,
                haste_until_eot,
            } => {
                let objects: Vec<&PublicObject> = if matches!(filter, Filter::This) {
                    origin.object.into_iter().collect()
                } else {
                    on_board(filter)?
                };
                self.gain_control_worth(
                    view,
                    &objects,
                    *to,
                    aim,
                    *duration,
                    *untap,
                    *haste_until_eot,
                )?
            }
            Effect::ChooseLandwalk {
                lands,
                target,
                basic_only,
                duration,
            } => {
                let recipient = match target {
                    TargetSpec::EventObject => subject,
                    TargetSpec::ThisObject => origin.object,
                    _ => return None,
                };
                let objects: Vec<_> = recipient.into_iter().collect();
                landwalk::chosen_worth(self, view, origin, &objects, lands, *basic_only, *duration)?
            }
            Effect::ChooseSourceLandwalk { duration } => {
                let objects: Vec<_> = origin.object.into_iter().collect();
                landwalk::chosen_worth(self, view, origin, &objects, &Filter::Any, true, *duration)?
            }
            Effect::ModifySource { modifier, duration } => {
                let objects: Vec<_> = origin.object.into_iter().collect();
                self.modifier_worth(view, origin, &objects, modifier, *duration)?
            }
            Effect::ModifyTargets { modifier, duration } => {
                let objects: Vec<_> = subject.into_iter().collect();
                self.modifier_worth(view, origin, &objects, modifier, *duration)?
            }
            Effect::PumpTargetSlot {
                slot,
                power,
                toughness,
                keywords,
                duration,
            } => {
                // This evaluator carries one aim, not bindings for both instances.
                // Never value a second-slot modifier against the first target.
                let target = match slot {
                    baylee_cards_dsl::TargetSlot::This => origin.object,
                    baylee_cards_dsl::TargetSlot::First => subject,
                    baylee_cards_dsl::TargetSlot::Second
                    | baylee_cards_dsl::TargetSlot::Third
                    | baylee_cards_dsl::TargetSlot::Attached
                    | baylee_cards_dsl::TargetSlot::EventObject => return None,
                };
                let objects: Vec<&PublicObject> = target.into_iter().collect();
                let p = i32::try_from(count(*power)?).unwrap_or(0);
                let t = i32::try_from(count(*toughness)?).unwrap_or(0);
                self.pump(view, &objects, (p, t, keywords.bits()), *duration)
            }
            Effect::PumpTarget {
                power,
                toughness,
                keywords,
                duration,
            } => {
                let objects: Vec<&PublicObject> = subject.into_iter().collect();
                let p = i32::try_from(count(*power)?).unwrap_or(0);
                let t = i32::try_from(count(*toughness)?).unwrap_or(0);
                self.pump(view, &objects, (p, t, keywords.bits()), *duration)
            }
            Effect::PumpFilter {
                filter,
                controlled_by,
                power,
                toughness,
                keywords,
                duration,
            } => {
                let owners = match controlled_by {
                    Some(rel) => Some(self.players(view, *rel, aim)?),
                    None => None,
                };
                let objects: Vec<&PublicObject> = on_board(filter)?
                    .into_iter()
                    .filter(|o| {
                        owners
                            .as_ref()
                            .is_none_or(|owners| owners.contains(&o.controller))
                    })
                    .collect();
                let p = i32::try_from(count(*power)?).unwrap_or(0);
                let t = i32::try_from(count(*toughness)?).unwrap_or(0);
                self.pump(view, &objects, (p, t, keywords.bits()), *duration)
            }
            Effect::Proliferate => {
                view.battlefield
                    .iter()
                    .map(|o| self.proliferate_object(view, o).max(0))
                    .sum::<i64>()
                    + view
                        .seats
                        .iter()
                        .map(|p| self.proliferate_player(view, p.player).max(0))
                        .sum::<i64>()
            }
            Effect::AnotherCounterOfEachKind { .. } => match aim {
                Aim::Player(player) => self.proliferate_player(view, player),
                _ => subject.map_or(0, |o| self.proliferate_object(view, o)),
            },
            Effect::IncreaseSpeed => {
                if view.seat(me).is_some_and(|seat| seat.speed < 4) {
                    40
                } else {
                    0
                }
            }
            // Experience: what a card that hands it out scales with, for the
            // rest of the game.
            Effect::PlayerCounters { who, kind, amount }
                if *kind == baylee_cards_dsl::counters::EXPERIENCE =>
            {
                let n = count(*amount)?;
                self.players(view, *who, aim)?
                    .into_iter()
                    .map(|p| if self.hostile(p, me) { -60 * n } else { 60 * n })
                    .sum()
            }
            Effect::Energy { who, amount } => {
                let n = count(*amount)?;
                let seats = self.players(view, *who, aim)?;
                if seats.contains(&me) {
                    evaluation.energy_gained = evaluation.energy_gained.saturating_add(n.max(0));
                }
                seats
                    .into_iter()
                    .map(|p| if self.hostile(p, me) { -40 * n } else { 40 * n })
                    .sum()
            }
            Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::TappedPower,
            } if self.profile.plays(crate::AIProfile::STATION_ACTIVATION) => match subject {
                Some(o) => self.station_charge_worth(view, o, self.best_station_power(view, o)),
                None => 0,
            },
            Effect::AddCounter { kind, amount } | Effect::PutCountersDivided { kind, amount } => {
                match subject {
                    Some(o) => self.counters(view, o, *kind, count(*amount)?)?,
                    None => 0,
                }
            }
            Effect::PutCounterChoice {
                choices, amount, ..
            } => match subject {
                Some(o) => {
                    let n = count(*amount)?;
                    // None written: one of the kinds it already has.
                    let kinds: Vec<_> = if choices.is_empty() {
                        o.counters
                            .iter()
                            .filter(|entry| entry.count > 0)
                            .filter_map(|entry| counter_from_view(entry.kind))
                            .collect()
                    } else {
                        choices.to_vec()
                    };
                    kinds
                        .into_iter()
                        .filter_map(|kind| self.counters(view, o, kind, n))
                        .max()
                        .unwrap_or(0)
                }
                None => 0,
            },
            Effect::AddCounterSource { kind, amount } => match origin.object {
                Some(o) => self.counters(view, o, *kind, count(*amount)?)?,
                None => 0,
            },
            Effect::PutEachCounterKindFromSource { .. } => match (subject, origin.object) {
                (Some(target), Some(src)) => src
                    .counters
                    .iter()
                    .filter(|entry| entry.count > 0)
                    .filter_map(|entry| {
                        self.counters(view, target, counter_from_view(entry.kind)?, 1)
                    })
                    .sum(),
                _ => 0,
            },
            Effect::PutAllCountersFrom {
                donor: CounterDonor::JustPut { one_of_each },
                ..
            } => subject.map_or(0, |target| {
                just_put(view, origin.id, *one_of_each)
                    .into_iter()
                    .filter_map(|(kind, n)| self.counters(view, target, kind, n))
                    .sum()
            }),
            Effect::PutAllCountersFrom { .. } => match (subject, origin.object) {
                (Some(target), Some(src)) => src
                    .counters
                    .iter()
                    .filter(|entry| entry.count > 0)
                    .filter_map(|entry| {
                        self.counters(
                            view,
                            target,
                            counter_from_view(entry.kind)?,
                            i64::from(entry.count),
                        )
                    })
                    .sum(),
                _ => 0,
            },
            Effect::SetClassLevel(level) => self.class_upgrade_worth(view, origin, *level)?,
            Effect::AddCountersUpTo {
                kind,
                amount,
                maximum,
            } => match origin.object {
                Some(o) => {
                    let existing: u32 = o
                        .counters
                        .iter()
                        .filter(|entry| entry.kind == counter_view(*kind))
                        .map(|entry| u32::from(entry.count))
                        .sum();
                    let room = u32::from(*maximum).saturating_sub(existing);
                    self.counters(view, o, *kind, count(*amount)?.min(i64::from(room)))?
                        .max(0)
                }
                None => 0,
            },
            Effect::AddCounterFilter {
                filter,
                kind,
                amount,
            } => {
                let n = count(*amount)?;
                on_their_board(filter)?
                    .into_iter()
                    .map(|o| self.counters(view, o, *kind, n))
                    .sum::<Option<i64>>()?
            }
            // At least the damage exchange is known; prevention and replacement
            // effects can reduce the incidental life gain, so do not rely on it.
            Effect::DealDamage { amount, .. }
            | Effect::GrantorDealsDamage { amount, .. }
            | Effect::DealDamageEvenly { amount, .. }
            | Effect::DealDamageWithCappedLifeGain { amount }
            | Effect::DealDamageWithLimitedLifeGain { amount, .. } => {
                // Defeating a battle may benefit its controller rather than
                // remove their resource; its back-face value is not modelled.
                if matches!(aim, Aim::Object(_))
                    && subject.is_some_and(|o| o.types.contains(TypeSet::BATTLE))
                {
                    return None;
                }
                let n = count(*amount)?;
                match aim {
                    Aim::Player(p) => {
                        let d = hurt(view, p, n);
                        if self.hostile(p, me) { d } else { -d }
                    }
                    _ => subject.map_or(0, |o| self.damage_object(view, o, n)),
                }
            }
            // The spell's own damage: what would not be lethal stays on the
            // creature, the rest reaches its controller.
            Effect::DealDamageExcessToController {
                dealer: baylee_cards_dsl::TargetSlot::This,
                amount,
                only_with_trample: false,
                ..
            } => {
                let Some(o) = subject else {
                    return Some(0);
                };
                let n = count(*amount)?;
                let excess = hurt(
                    view,
                    o.controller,
                    n - crate::tactics::damage_to_finish(o).min(n),
                );
                self.damage_object(view, o, n)
                    + if self.hostile(o.controller, me) {
                        excess
                    } else {
                        -excess
                    }
            }
            Effect::DamagePermanentAndController {
                target,
                permanent_amount,
                controller_amount,
            } => {
                let subject = match target {
                    TargetSpec::ThisObject => origin.object,
                    TargetSpec::EventObject => {
                        evaluation.event_object.and_then(|id| view.object(id))
                    }
                    _ => subject,
                };
                let Some(o) = subject else {
                    return Some(0);
                };
                let permanent = count(*permanent_amount)?;
                let controller = count(*controller_amount)?;
                if permanent > 0 && o.types.contains(TypeSet::BATTLE) {
                    return None;
                }
                let object_damage = if permanent > 0 {
                    self.damage_object(view, o, permanent)
                } else {
                    0
                };
                let to_controller = hurt(view, o.controller, controller);
                let player_damage = if self.hostile(o.controller, me) {
                    to_controller
                } else {
                    -to_controller
                };
                object_damage + player_damage
            }
            // Every creature goes home to its owner (CR 108.3).
            Effect::AllCreaturesToOwner => view
                .battlefield
                .iter()
                .filter(|o| creature(o) && o.owner != o.controller)
                .map(|o| {
                    let worth = 2 * Self::permanent_worth(view, o);
                    if o.owner == me {
                        worth
                    } else if o.controller == me {
                        -worth
                    } else {
                        0
                    }
                })
                .sum(),
            Effect::CounterTargetSpell
            | Effect::CounterTargetSpellToExile
            | Effect::CounterTargetAbility
            | Effect::CounterTargetSpellOrAbility => subject.map_or(0, |o| {
                if !self.hostile(o.controller, me) {
                    return -(200 + i64::from(o.mana_value) * 100);
                }
                if !crate::tactics::counterable(o) || crate::tactics::only_replaces_itself(o) {
                    return 0;
                }
                200 + i64::from(o.mana_value) * 100 + self.aimed_at_this_seat(view, o)
            }),
            Effect::SacrificeSelf | Effect::ExileSource => {
                -origin.object.map_or(0, |o| Self::permanent_worth(view, o))
            }
            // Back on top: the card comes again next draw, for its price.
            Effect::PutSourceOnTopOfLibrary => {
                -(origin.object.map_or(0, |o| i64::from(o.mana_value)) * 60 + 60)
            }
            // An opponent with that few cards left has as many draws to live.
            Effect::ExileAllButBottom { who, keep, .. } => self
                .players(view, *who, aim)?
                .into_iter()
                .map(|p| {
                    let lost = view
                        .seat(p)
                        .map_or(0, |s| s.library_count.saturating_sub(*keep));
                    let worth =
                        i64::from(lost) * 10 + if lost > 0 && *keep < 10 { 5_000 } else { 0 };
                    if self.hostile(p, me) { worth } else { -worth }
                })
                .sum(),
            Effect::Mill { amount, target } => {
                let n = count(*amount)?;
                self.players(view, *target, aim)?
                    .into_iter()
                    .map(|p| if self.hostile(p, me) { n * 10 } else { -n * 10 })
                    .sum()
            }
            // Recording an activation's payment is bookkeeping for its linked
            // mana ability. Exiling a hand card with its own continuing cast
            // permission moves that card without changing its material value.
            // The surrounding effects carry the activation's worth in both cases.
            Effect::GrantProtectionFromChosenColorUntilEot { filter } => {
                let objects: Vec<&PublicObject> = if matches!(filter, Filter::This) {
                    subject.into_iter().collect()
                } else {
                    on_board(filter)?
                };
                objects
                    .into_iter()
                    .map(|o| self.prevent(view, o, false))
                    .sum()
            }
            // The card that just died is spent either way; what the exile
            // buys ("if you do, …") carries the worth, and haunt moves a card
            // that is in the graveyard already. The view does not say who has
            // the city's blessing (ascend).
            Effect::AddMana { .. }
            | Effect::ActivateOnlyIf { .. }
            | Effect::ExileSourceHaunting
            | Effect::Ascend
            | Effect::ExileEventCardFromGraveyard
            | Effect::ChooseColor
            | Effect::NoteActivationMana
            // The spell does what it does; only its card goes elsewhere.
            | Effect::InsteadOfGraveyard { .. }
            | Effect::LinkRemembered
            | Effect::HoldRemembered(_)
            | Effect::HoldRememberedWhereFound
            | Effect::NameOf { .. }
            | Effect::MoveRemembered(_)
            | Effect::LinkPermanent { .. }
            | Effect::ExileChosenFromHandWithSourceAndCast(_) => 0,
            _ => return None,
        })
    }

    /// Value of forcing `blocker` to block `attacker` this combat or turn.
    fn provoke_worth(
        view: &PlayerView,
        attacker: &PublicObject,
        blocker: &PublicObject,
        hostile_blocker: bool,
    ) -> i64 {
        if !hostile_blocker {
            return -100;
        }
        let (Some(att_f), Some(blk_f)) = (
            crate::combat::Fighter::from_object(attacker),
            crate::combat::Fighter::from_object(blocker),
        ) else {
            return -50;
        };
        if has(blocker, KeywordSet::CANT_BLOCK) || !crate::combat::could_block(att_f, blk_f) {
            return -50;
        }
        let e = crate::combat::exchange(att_f, blk_f);
        let att_worth = Self::permanent_worth(view, attacker);
        let blk_worth = Self::permanent_worth(view, blocker);
        if e.blocker_dies && !e.attacker_dies {
            blk_worth + 50
        } else if e.blocker_dies && e.attacker_dies {
            (blk_worth - att_worth) + 25
        } else if e.attacker_dies {
            -att_worth - 50
        } else {
            -30
        }
    }

    fn goad_worth(&self, view: &PlayerView, object: &PublicObject) -> i64 {
        let me = view.seat;
        if !creature(object) {
            return 0;
        }
        if !self.hostile(object.controller, me) {
            return -250;
        }
        if has(object, KeywordSet::DEFENDER) || has(object, KeywordSet::CANT_ATTACK) {
            return 20;
        }
        let power = i64::from(object.power.unwrap_or(0).max(0));
        let has_other_victim = view.seats.iter().any(|s| {
            s.loss.is_none()
                && s.player != me
                && s.player != object.controller
                && self.hostile(object.controller, s.player)
        });
        if has_other_victim {
            160 + power * 45
        } else {
            let my_life = view.seat(me).map_or(20, |s| i64::from(s.life));
            if power >= my_life {
                -150
            } else {
                80 + power * 20
            }
        }
    }

    /// Compare the skipped untap with the reflexive effect and exertion
    /// triggers. No ability is on the stack during declaration (CR 508.1g).
    #[must_use]
    pub fn exert_attacker(&self, view: &PlayerView, attacker: ObjectId) -> bool {
        let Some(object) = view.object(attacker) else {
            return false;
        };
        let effects = printed_list(object)
            .iter()
            .find_map(baylee_engine::trigger::attack_exertion)
            .unwrap_or_default();
        self.exert_may_worth(view, Origin::of(view, attacker), effects, 0)
    }

    /// Whether `"you may exert ~"` (`[Effect::ExertSource]`) is worth taking
    /// given a trailing reflexive payoff or any `Trigger::Exerted` listeners on
    /// this seat's battlefield (CR 701.43a, CR 603.12).
    pub(crate) fn exert_may_worth(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        context_effects: &[Effect],
        x: u32,
    ) -> bool {
        use baylee_cards_dsl::{ReflexiveEvent, ReflexiveWhen};
        let exert_delta = self
            .effects_worth(view, origin, &[Effect::ExertSource], Aim::Source, x)
            .unwrap_or(-60);
        let payoff_at = |effects: &[Effect], req: Option<TargetReq>| -> Option<i64> {
            match req {
                None => self.effects_worth(view, origin, effects, Aim::Source, x),
                Some(r) => {
                    let candidates = self.aims(view, origin, &r.spec)?;
                    if candidates.len() < usize::from(r.min) {
                        return Some(i64::MIN / 4);
                    }
                    let mut best = (r.min == 0).then_some(0_i64);
                    for aim in candidates {
                        let w = self.effects_worth(view, origin, effects, aim, x)?;
                        best = Some(best.map_or(w, |b| b.max(w)));
                    }
                    Some(best.unwrap_or(i64::MIN / 4))
                }
            }
        };
        for eff in context_effects {
            match eff {
                Effect::Reflexive {
                    when: ReflexiveEvent::ExertedThis,
                    effects,
                    target,
                } => {
                    let req = target.map(|spec| match spec {
                        TargetSpec::ObjectOfEachOpponent(_) => TargetReq::up_to(spec, u8::MAX),
                        _ => TargetReq::one(spec),
                    });
                    return payoff_at(effects, req)
                        .is_none_or(|w| w.saturating_add(exert_delta) >= 0);
                }
                Effect::ReflexiveTrigger {
                    when: ReflexiveWhen::Event(ReflexiveEvent::ExertedThis),
                    effects,
                    targets,
                    ..
                } => {
                    return payoff_at(effects, *targets)
                        .is_none_or(|w| w.saturating_add(exert_delta) >= 0);
                }
                _ => {}
            }
        }
        let mut any_listener = false;
        let mut total = 0_i64;
        for o in view.battlefield_of(view.seat) {
            if o.status.is_phased_out() {
                continue;
            }
            for ability in printed_list(o) {
                let AbilityDef::Triggered {
                    trigger: Trigger::Exerted(filter),
                    effects,
                    targets,
                    ..
                } = ability
                else {
                    continue;
                };
                let matches_src = if matches!(filter, Filter::This) {
                    o.id == origin.id
                } else {
                    origin.object.is_none_or(|src| {
                        self.filter_matches(filter, view, src, ZoneRef::Battlefield, Some(o.id))
                            != Some(false)
                    })
                };
                if !matches_src {
                    continue;
                }
                any_listener = true;
                let Some(val) = payoff_at(effects, *targets) else {
                    return true;
                };
                total = total.saturating_add(val);
            }
        }
        any_listener && total.saturating_add(exert_delta) >= 0
    }

    /// Tapping status and controller determine the immediate value of untapping.
    fn untap_worth(&self, view: &PlayerView, object: &PublicObject) -> i64 {
        if !object.status.contains(ObjectStatus::TAPPED) {
            0
        } else if self.hostile(object.controller, view.seat) {
            -20
        } else if makes_mana(object) {
            40
        } else {
            30
        }
    }

    /// `o` phased out until its controller's next untap step (CR 702.26, 502.1).
    ///
    /// Unlike [`Self::bounce`], phasing out costs no mana to recast and keeps
    /// tokens and counters intact (CR 702.26d); it removes an opposing
    /// permanent for one round or saves a doomed friendly permanent.
    fn phase_out_worth(&self, view: &PlayerView, o: &PublicObject) -> i64 {
        let tempo = 40 + i64::from(o.power.unwrap_or(0).max(0)) * 35;
        if self.hostile(o.controller, view.seat) {
            if self.answered(view, o) {
                return 0;
            }
            if creature(o) {
                let pressure =
                    hurt(view, view.seat, i64::from(o.power.unwrap_or(0).max(0))).min(material(o));
                tempo.max(pressure)
            } else {
                50 + i64::from(o.mana_value) * 15
            }
        } else if self.doomed(view, o) {
            Self::permanent_worth(view, o) - tempo / 2
        } else {
            -tempo
        }
    }

    fn class_upgrade_worth(&self, view: &PlayerView, origin: Origin<'_>, level: u8) -> Option<i64> {
        let Some(object) = origin.object else {
            return Some(0);
        };
        let sign = if self.hostile(object.controller, view.seat) {
            -1
        } else {
            1
        };
        let change = i64::from(level) - i64::from(object.class_level.unwrap_or(1));
        if self.profile.plays(crate::AIProfile::CLASS_UPGRADES) {
            return Some(sign * change * (CARD * 3 / 4));
        }

        // Preserve the old valuation for frozen profiles. Class upgrades
        // added a counter. Wizard Class also drew directly at level two and
        // carried a triggered ability grant that the evaluator did not read
        // at level three. The engine still executes the current printed rules.
        let rules = object.rules.or_else(|| object.card.map(Into::into));
        if rules.is_some_and(|face| face.card == baylee_core::generated::index::WIZARD_CLASS) {
            return match level {
                2 => Some(sign * 40 + self.draw_worth(view, view.seat, 2)),
                3 => None,
                _ => Some(sign * 40),
            };
        }
        Some(sign * 40)
    }

    /// One shield can save its permanent once, even against multiple blockers.
    fn regeneration_worth(&self, view: &PlayerView, object: &PublicObject) -> i64 {
        if has(object, KeywordSet::INDESTRUCTIBLE) {
            return 0;
        }
        let value = Self::permanent_worth(view, object);
        self.prevent(view, object, false).clamp(-value, value)
    }

    /// The same characteristic change has the same value on a target or source.
    #[allow(clippy::too_many_lines)]
    fn modifier_worth(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        objects: &[&PublicObject],
        modifier: &Modifier,
        duration: Duration,
    ) -> Option<i64> {
        Some(match modifier {
            Modifier::NextSpellUncounterable
            | Modifier::OneSpellManaAnyType
            | Modifier::NextDrawWish
            | Modifier::GraveyardVampireOnce => {
                permissions::worth(self, view, origin, modifier, &Cost::FREE)?
            }
            Modifier::ModifyPT(p, t) => {
                self.pump(view, objects, (i32::from(*p), i32::from(*t), 0), duration)
            }
            Modifier::AddKeyword(k) => self.pump(view, objects, (0, 0, k.bits()), duration),
            Modifier::Goaded | Modifier::MustAttackPlayer(_) | Modifier::MustAttackSeats(_) => {
                objects.iter().map(|o| self.goad_worth(view, o)).sum()
            }
            Modifier::AssignsNoCombatDamage => objects
                .iter()
                .map(|o| {
                    let dmg = i64::from(o.power.unwrap_or(0).max(0)) * 70;
                    if self.hostile(o.controller, view.seat) {
                        dmg
                    } else {
                        -dmg
                    }
                })
                .sum(),
            Modifier::MustBlock => objects
                .iter()
                .map(|o| {
                    if !creature(o) || o.status.contains(ObjectStatus::TAPPED) {
                        0
                    } else if self.hostile(o.controller, view.seat) {
                        60
                    } else {
                        -60
                    }
                })
                .sum(),
            Modifier::MustBeBlockedByAtLeastIfAble(_) => objects
                .iter()
                .map(|o| {
                    if !creature(o) {
                        0
                    } else if self.hostile(o.controller, view.seat) {
                        -40
                    } else {
                        40
                    }
                })
                .sum(),
            Modifier::CantAttackUnlessCoAttackers { .. }
            | Modifier::CantBlockUnlessCoBlockers { .. }
            | Modifier::CantAttackUnlessGreaterPowerAttacks
            | Modifier::CantBlockUnlessGreaterPowerBlocks => objects
                .iter()
                .map(|o| {
                    if !creature(o) {
                        0
                    } else if self.hostile(o.controller, view.seat) {
                        50
                    } else {
                        -50
                    }
                })
                .sum(),
            Modifier::PlayerCantCast { who, .. }
            | Modifier::PlayerCantActivateNonMana { who }
            | Modifier::SpellsCantBeCountered { who, .. } => {
                let players = self.seats(*who, view)?;
                self.player_modifier_worth(view, &players, modifier)?
            }
            Modifier::CantActivate => objects
                .iter()
                .map(|o| self.lock_worth(view, o, duration))
                .sum(),
            Modifier::PreventDamageToIt => {
                objects.iter().map(|o| self.prevent(view, o, false)).sum()
            }
            Modifier::PreventDamageFromIt => {
                objects.iter().map(|o| self.prevent(view, o, true)).sum()
            }
            Modifier::PreventDamageFrom(_)
            | Modifier::PreventDamagePerSource { .. }
            | Modifier::PreventDamageToAffectedPerSource { .. } => {
                objects.iter().map(|o| self.prevent(view, o, false)).sum()
            }
            // Cumulative upkeep asks later payment questions, which `pays_tax`
            // values when they are offered. Its grant adds no immediate value
            // of its own and must not hide the effect that returned the body.
            Modifier::GrantTriggered { effects, .. }
            | Modifier::GrantTriggeredDefinition(AbilityDef::Triggered { effects, .. })
                if Effect::is_cumulative_upkeep(effects) =>
            {
                0
            }
            // What phased out in the same breath is gone, not away for a turn.
            Modifier::CantPhaseIn => {
                let first = objects.first().copied()?;
                self.removal(view, first) - self.phase_out_worth(view, first)
            }
            Modifier::CantPhaseOut => {
                let first = objects.first().copied()?;
                if !has(first, KeywordSet::PHASING) {
                    0
                } else if self.hostile(first.controller, view.seat) {
                    -60
                } else {
                    60
                }
            }
            // A later destination changes no resource now. A type, a colour or
            // a subtype changes what other cards say about the object and
            // nothing by itself.
            Modifier::ExileInsteadOfLeavingBattlefield
            | Modifier::ReplaceDamage { .. }
            | Modifier::ReplaceOrPreventDamageWithThen { .. }
            | Modifier::PreventDamageRemovingCounters { .. }
            | Modifier::PreventDamageToAffectedIfAtMost(_)
            | Modifier::DamageCantBePrevented
            | Modifier::AddType(_)
            | Modifier::RemoveType(_)
            | Modifier::AddSubtype(_)
            | Modifier::AllCreatureTypes
            | Modifier::LoseAllCreatureTypes
            | Modifier::AddColor(_)
            | Modifier::SetColor(_)
            | Modifier::SetColorToChosen => 0,
            _ => return None,
        })
    }

    /// What it is worth that none of `o`'s activated abilities can be
    /// activated. A lock that lasts while it stays tapped counts on its
    /// controller's own turn alone: put on it before, it is gone with their
    /// untap step.
    fn lock_worth(&self, view: &PlayerView, o: &PublicObject, duration: Duration) -> i64 {
        let uses = makes_mana(o)
            || printed_list(o).iter().any(|ability| {
                matches!(
                    ability,
                    AbilityDef::Activated { .. }
                        | AbilityDef::ActivatedConditional { .. }
                        | AbilityDef::Loyalty { .. }
                )
            });
        if !uses || (duration == Duration::WhileAffectedTapped && !view.is_active(o.controller)) {
            return 0;
        }
        let worth = 40 + Self::permanent_worth(view, o) / 2;
        if self.hostile(o.controller, view.seat) {
            worth
        } else {
            -worth
        }
    }

    fn player_modifier_worth(
        &self,
        view: &PlayerView,
        players: &[PlayerId],
        modifier: &Modifier,
    ) -> Option<i64> {
        let per_player: i64 = match modifier {
            Modifier::PlayerCantCast { .. } | Modifier::PlayerCantActivateNonMana { .. } => -120,
            Modifier::SpellsCantBeCountered { .. } => 40,
            Modifier::ModifyLifeGain { op, .. } => match op {
                baylee_cards_dsl::LifeGainOp::Multiply(0) => -40,
                baylee_cards_dsl::LifeGainOp::Lose => -60,
                baylee_cards_dsl::LifeGainOp::Multiply(1)
                | baylee_cards_dsl::LifeGainOp::Add(0) => 0,
                baylee_cards_dsl::LifeGainOp::Multiply(_)
                | baylee_cards_dsl::LifeGainOp::Add(_) => 30,
            },
            Modifier::ReplaceDamage { .. } | Modifier::ReplaceOrPreventDamageWithThen { .. } => 0,
            _ => return None,
        };
        let total = players
            .iter()
            .map(|&player| {
                if self.hostile(player, view.seat) {
                    -per_player
                } else {
                    per_player
                }
            })
            .sum();
        Some(total)
    }

    #[allow(clippy::too_many_arguments)]
    fn gain_control_worth(
        &self,
        view: &PlayerView,
        objects: &[&PublicObject],
        to: PlayerRel,
        aim: Aim,
        duration: Duration,
        untap: bool,
        haste_until_eot: bool,
    ) -> Option<i64> {
        let recipients = self.players(view, to, aim)?;
        let Some(&recipient) = recipients.first() else {
            return Some(0);
        };
        let to_hostile = self.hostile(recipient, view.seat);
        let temporary = matches!(
            duration,
            Duration::UntilEndOfTurn | Duration::UntilEndOfCombat
        );
        let total = objects
            .iter()
            .map(|o| {
                let currently_hostile = self.hostile(o.controller, view.seat);
                let mut value = if currently_hostile == to_hostile {
                    0
                } else {
                    let base = material(o).max(100);
                    let swing = if temporary {
                        let power = i64::from(o.power.unwrap_or(0).max(0));
                        let attack_bonus = if creature(o) && (untap || haste_until_eot) {
                            power * 40
                        } else {
                            0
                        };
                        base / 2 + attack_bonus
                    } else {
                        base * 2
                    };
                    if currently_hostile && !to_hostile {
                        swing
                    } else {
                        -swing
                    }
                };
                if untap && o.status.contains(ObjectStatus::TAPPED) {
                    let untap_delta = self.untap_worth(view, o).abs();
                    value += if to_hostile {
                        -untap_delta
                    } else {
                        untap_delta
                    };
                }
                value
            })
            .sum();
        Some(total)
    }

    fn random_discard_cost(view: &PlayerView, except: ObjectId) -> Option<i64> {
        let card_value = Self::card_value(view);
        let (sum, count) = view
            .hand
            .iter()
            .filter(|card| card.id != except)
            .fold((0_i64, 0_i64), |(sum, n), card| {
                (sum.saturating_add(card_value(&card.id).max(0) + 50), n + 1)
            });
        (count > 0).then(|| sum / count)
    }

    fn discard_hand_cost(view: &PlayerView) -> i64 {
        let card_value = Self::card_value(view);
        view.hand
            .iter()
            .map(|card| card_value(&card.id).max(0) + 50)
            .sum()
    }

    /// What paying `cost` from `origin` gives up now; `None` for a cost this
    /// seat cannot price or cannot pay.
    ///
    /// Exhaustive with no wildcard, as [`crate::activate`]'s `consumes` is:
    /// a new cost part is a compile error here, not a free price.
    #[allow(clippy::too_many_lines)] // One arm per cost part.
    pub(crate) fn cost_worth(
        &self,
        view: &PlayerView,
        origin: Origin<'_>,
        cost: &Cost,
    ) -> Option<i64> {
        let me = view.seat;
        let mut total = i64::from(cost.mana.cmc()) * Self::mana_price(view);
        let own = |filter: &Filter, keep: &dyn Fn(&PublicObject) -> bool| -> Vec<&PublicObject> {
            view.battlefield_of(me)
                .filter(|o| {
                    keep(o)
                        && self.filter_matches(
                            filter,
                            view,
                            o,
                            ZoneRef::Battlefield,
                            Some(origin.id),
                        ) == Some(true)
                })
                .collect()
        };
        let card_value = Self::card_value(view);
        for part in cost.parts {
            total += match part {
                CostPart::TapSelf => match origin.object {
                    Some(o) if creature(o) => self.creature_tap_price(view, o)?,
                    Some(o) if makes_mana(o) => Self::mana_price(view),
                    _ => 0,
                },
                // Exerting leaves the source usable now, but gives up its
                // next untap. Price that future use without the current
                // combat restriction imposed by `creature_tap_price`.
                CostPart::ExertSelf => {
                    let o = origin.object?;
                    if creature(o) {
                        60 + i64::from(o.power.unwrap_or(0).max(0)) * 30
                            + i64::from(o.toughness.unwrap_or(0).max(0)) * 20
                    } else if makes_mana(o) {
                        Self::mana_price(view)
                    } else {
                        return None;
                    }
                }
                CostPart::UntapSelf
                | CostPart::UntapOther(_)
                | CostPart::PayLifeX
                | CostPart::PayEnergyX
                | CostPart::TapX(_)
                | CostPart::SacrificeX(_)
                | CostPart::DiscardX(_)
                | CostPart::RevealFromHandX(_)
                | CostPart::ExileFromGraveyardX(_)
                | CostPart::Behold(_)
                | CostPart::BeholdAndExile(_)
                | CostPart::RevealSelfFromHand
                | CostPart::RevealChosenPlayer
                | CostPart::WaterbendX => 0,
                CostPart::RevealFromHand(filter) => {
                    if view
                        .hand
                        .iter()
                        .any(|h| h.id != origin.id && hand_matches(filter, h) == Some(true))
                    {
                        0
                    } else {
                        return None;
                    }
                }
                CostPart::PayCommanderColors => {
                    if !crate::activate::life_ok(view, cost) {
                        return None;
                    }
                    i64::from(crate::activate::commander_color_count(view)?) * life_price(view, me)
                }
                CostPart::SacrificeAll(filter) => own(filter, &|_| true)
                    .into_iter()
                    .map(|o| self.given_up(view, o))
                    .sum(),
                CostPart::SacrificeSelf => {
                    let o = origin.object?;
                    // What is spent is the permanent as a source of mana or
                    // a body; its other uses are the one being made.
                    let worth = if o.types.contains(TypeSet::LAND) && !creature(o) {
                        land_worth(view, o, false)
                    } else {
                        Self::permanent_worth(view, o)
                    };
                    self.spent(view, o, worth)
                }
                // The exact Equipment is not exposed as a payment choice;
                // price it conservatively like another sacrificed permanent.
                CostPart::SacrificeGrantor | CostPart::Forage => 50,
                CostPart::Either(a, b) => {
                    match (
                        self.cost_worth(view, origin, a),
                        self.cost_worth(view, origin, b),
                    ) {
                        (Some(wa), Some(wb)) => wa.min(wb),
                        (Some(w), None) | (None, Some(w)) => w,
                        (None, None) => return None,
                    }
                }
                CostPart::Sacrifice(filter) | CostPart::ExilePermanent(filter) => {
                    own(filter, &|_| true)
                        .into_iter()
                        .map(|o| self.given_up(view, o))
                        .min()?
                }
                CostPart::PayLife(n) | CostPart::DealDamageToYou(n) => {
                    if !crate::activate::life_ok(view, cost) {
                        return None;
                    }
                    i64::from(*n) * life_price(view, me)
                }
                CostPart::Discard(filter) | CostPart::ExileFromHand(filter) => view
                    .hand
                    .iter()
                    .filter(|h| h.id != origin.id && hand_matches(filter, h) == Some(true))
                    .map(|h| card_value(&h.id).max(0) + 50)
                    .min()?,
                CostPart::PayEnergy(n) => i64::from(*n) * 25,
                // The last card drawn is, to the AI, one card from the hand.
                CostPart::DiscardRandom | CostPart::DiscardLastDrawnThisTurn => {
                    Self::random_discard_cost(view, origin.id)?
                }
                CostPart::DiscardHand => Self::discard_hand_cost(view),
                CostPart::DiscardSelf => card_value(&origin.id).max(0),
                CostPart::ExileSelf | CostPart::PutSelfOnLibraryBottom => origin
                    .object
                    .filter(|o| view.battlefield.iter().any(|b| b.id == o.id))
                    .map_or(50, |o| Self::permanent_worth(view, o)),
                CostPart::ReturnSelfToHand => origin
                    .object
                    .map_or(50, |o| i64::from(o.mana_value) * 60 + 50),
                CostPart::RemoveCounterSelf { .. }
                | CostPart::RemoveCounterSelfX { .. }
                | CostPart::RemoveAnyCounter { .. }
                | CostPart::RemoveAnyCounterX { .. } => {
                    // A Tower healing charge persists between duels. Reserve
                    // it while life is comfortable; its normal five-life gain
                    // is worth this opportunity cost once life falls to ten.
                    let healing = origin
                        .object
                        .and_then(|o| o.token)
                        .and_then(baylee_cards::tokens::by_token_id)
                        .is_some_and(|t| {
                            std::ptr::eq(t, &raw const baylee_cards::tokens::TOWER_HEALING_POTION)
                        });
                    if healing {
                        220
                    } else if self.profile.plays(crate::AIProfile::RENEWABLE_RUN_CHARGES)
                        && run_charges::renewable(view, origin, part)
                    {
                        0
                    } else {
                        40
                    }
                }
                CostPart::PutCounterOnOther { filter, kind, n } => {
                    own(filter, &|o| o.id != origin.id)
                        .into_iter()
                        .map(|o| {
                            if *kind == baylee_cards_dsl::CounterKind::M1M1 {
                                if i32::from(o.toughness.unwrap_or(0)) <= i32::from(*n) {
                                    self.given_up(view, o)
                                } else {
                                    i64::from(*n) * 40
                                }
                            } else {
                                20
                            }
                        })
                        .min()?
                }
                CostPart::PutCounterSelf { .. }
                | CostPart::ExileFromGraveyard(_)
                | CostPart::ExileFromSingleGraveyard { .. }
                | CostPart::PayAttachedManaCost => 20,
                // They attack again, or block: a price that pays back.
                CostPart::MoveCard(moved) => match moved.from {
                    baylee_cards_dsl::CostFrom::YourHand => 60,
                    // A spell of one's own that then does nothing.
                    baylee_cards_dsl::CostFrom::YourSpells => 120,
                    baylee_cards_dsl::CostFrom::YourGraveyard => 20,
                    baylee_cards_dsl::CostFrom::AnyGraveyard
                    | baylee_cards_dsl::CostFrom::Exile
                    | baylee_cards_dsl::CostFrom::ExiledWithThis => 5,
                },
                CostPart::ExileTopOfLibrary(n) => i64::from(*n) * 5,
                CostPart::Do(deed) => match deed {
                    CostDeed::Mill(n) => i64::from(*n) * 2,
                    CostDeed::UnattachSelf | CostDeed::UnattachGrantor => 10,
                    CostDeed::OthersGainLife(n) => i64::from(*n) * 4,
                    // Half a life total, mostly.
                    CostDeed::PayLife(_) => 40,
                },
                CostPart::TapOther(filter) => own(filter, &|o| {
                    o.id != origin.id && !o.status.contains(ObjectStatus::TAPPED)
                })
                .into_iter()
                .filter_map(|o| {
                    if creature(o) {
                        self.creature_tap_price(view, o)
                    } else if makes_mana(o) {
                        Some(Self::mana_price(view))
                    } else {
                        Some(0)
                    }
                })
                .min()?,
                CostPart::TapN { .. } => return None,
                CostPart::Crew(_) | CostPart::Saddle(_) | CostPart::Teamwork(_) => 80,
                CostPart::Waterbend(n) => i64::from(*n) * 15,
                CostPart::CraftMaterials { min, .. } => i64::from(*min) * 80,
                CostPart::CollectEvidence(mv) => i64::from(*mv) * 5,
                // Cards that come back as copies, one with every activation.
                CostPart::ExileForSymbols { least, .. } => i64::from(*least) * 5,
                CostPart::ReturnToHand(filter) => own(filter, &|_| true)
                    .into_iter()
                    .map(|o| i64::from(o.mana_value) * 60 + 50)
                    .min()?,
                CostPart::ReturnUnblockedAttacker => {
                    if view.phase != Phase::Combat
                        || !matches!(
                            view.step,
                            Step::DeclareBlockers
                                | Step::CombatDamageFirst
                                | Step::CombatDamage
                                | Step::CombatEnd
                        )
                    {
                        return None;
                    }
                    let pre_damage =
                        matches!(view.step, Step::DeclareBlockers | Step::CombatDamageFirst);
                    view.combat
                        .attackers
                        .iter()
                        .filter(|a| !a.blocked)
                        .filter_map(|a| view.object(a.creature))
                        .filter(|o| o.controller == me && creature(o))
                        .map(|o| {
                            let damage_given_up = if pre_damage {
                                i64::from(o.power.unwrap_or(0).max(0)) * 30
                            } else {
                                0
                            };
                            i64::from(o.mana_value) * 60 + 50 + damage_given_up
                        })
                        .min()?
                }
            };
        }
        Some(total)
    }

    /// A mana this seat spends now, by what else it could have done.
    ///
    /// The priority ladder asks after spells, so what is left is mana no
    /// spell here wants: worth keeping up while an instant is held, worth
    /// little on an opponent's turn, and worth nothing in an end step,
    /// where it is about to empty unused.
    pub(crate) fn mana_price(view: &PlayerView) -> i64 {
        if matches!(view.step, Step::End | Step::Cleanup) {
            return 5;
        }
        let answers = view.hand.iter().any(|c| {
            c.mana_value > 0
                && (c.types.contains(TypeSet::INSTANT)
                    || baylee_cards::by_index(c.card.index).is_some_and(|d| {
                        d.keywords_for_face(usize::from(c.card.face))
                            .contains(KeywordSet::FLASH)
                    }))
        });
        if answers {
            120
        } else if !view.is_active(view.seat) {
            10
        } else {
            40
        }
    }

    /// What tapping this seat's creature `o` gives up now; `None` before
    /// its attack, where the answer used to be "wait until after combat" and
    /// still is.
    ///
    /// After this seat's combat it stays tapped through the next opponent's
    /// turn, so the price is a blocker; on an opponent's turn it is a
    /// blocker until blocks are declared, and nothing after.
    fn creature_tap_price(&self, view: &PlayerView, o: &PublicObject) -> Option<i64> {
        let mine = view.is_active(view.seat);
        let before_combat = matches!(view.phase, Phase::Beginning | Phase::FirstMain)
            || view.phase == Phase::Combat && view.step == Step::CombatBegin;
        if mine && before_combat {
            return None;
        }
        let blocks_ahead = mine
            || before_combat
            || view.phase == Phase::Combat && view.step == Step::DeclareAttackers;
        let threat = view.battlefield.iter().any(|c| {
            self.hostile(c.controller, view.seat) && creature(c) && c.power.unwrap_or(0) > 0
        });
        Some(if blocks_ahead && threat {
            60 + i64::from(o.power.unwrap_or(0).max(0)) * 30
                + i64::from(o.toughness.unwrap_or(0).max(0)) * 20
        } else {
            0
        })
    }

    /// The answer to an activated or loyalty ability's target question, by
    /// the measure that chose to activate it. `None` for every other
    /// question, and for one whose candidates this measure cannot read.
    pub(crate) fn ability_targets(
        &self,
        view: &PlayerView,
        offer: crate::tactics::Offer<'_>,
        context: &baylee_engine::engine::DecisionContext<'_>,
    ) -> Option<baylee_engine::choice::PlayerAction> {
        let printed = context.printed?;
        let def = baylee_cards::by_index(printed.card())?
            .abilities_for_face(usize::from(printed.face()))
            .get(usize::try_from(context.ability_index?).ok()?)?;
        if context.second_instance
            || !matches!(
                def,
                AbilityDef::Activated { .. }
                    | AbilityDef::ActivatedConditional { .. }
                    | AbilityDef::Loyalty { .. }
            )
        {
            return None;
        }
        let origin = Origin::of(view, context.source?);
        let mut scored: Vec<(i64, Aim)> = offer
            .objects
            .iter()
            .map(|id| Aim::Object(*id))
            .chain(offer.players.iter().map(|p| Aim::Player(*p)))
            .filter_map(|aim| {
                Some((
                    self.effects_worth(view, origin, context.effects, aim, context.x)?,
                    aim,
                ))
            })
            .collect();
        if scored.is_empty() {
            return None;
        }
        scored.sort_by_key(|&(worth, aim)| (std::cmp::Reverse(worth), aim_key(aim)));
        let wanted = scored
            .iter()
            .take_while(|(worth, _)| *worth > 0)
            .count()
            .clamp(
                usize::try_from(offer.min).unwrap_or(usize::MAX),
                usize::try_from(offer.max).unwrap_or(usize::MAX),
            );
        if wanted > scored.len() {
            return None;
        }
        let mut objects = Vec::new();
        let mut players = Vec::new();
        for (_, aim) in scored.into_iter().take(wanted) {
            match aim {
                Aim::Object(id) => objects.push(id),
                Aim::Player(p) => players.push(p),
                Aim::Source | Aim::Nothing => {}
            }
        }
        Some(baylee_engine::choice::PlayerAction::ChooseTargets { objects, players })
    }

    fn repeat_each_worth(
        &self,
        view: &PlayerView,
        domain: baylee_cards_dsl::RepeatDomain,
        effects: &[Effect],
        evaluation: &mut Evaluation<'_>,
    ) -> Option<i64> {
        use baylee_cards_dsl::RepeatDomain;
        let Evaluation { origin, aim, x, .. } = *evaluation;
        match domain {
            RepeatDomain::EachPlayer
            | RepeatDomain::EachPlayerStartingWithYou
            | RepeatDomain::EachOpponent => {
                let rel = if matches!(
                    domain,
                    RepeatDomain::EachPlayer | RepeatDomain::EachPlayerStartingWithYou
                ) {
                    PlayerRel::EachPlayer
                } else {
                    PlayerRel::EachOpponent
                };
                let mut total = 0_i64;
                for p in self.seats(rel, view)? {
                    let mut iter_eval = *evaluation;
                    iter_eval.event_player = Some(p);
                    total = total.saturating_add(self.effects_worth_in(
                        view,
                        effects,
                        &mut iter_eval,
                    )?);
                    evaluation.created_tokens = iter_eval.created_tokens;
                }
                Some(total)
            }
            RepeatDomain::EachMatchingPermanent(filter) => {
                let mut total = 0_i64;
                for o in &view.battlefield {
                    if !self.filter_matches(
                        filter,
                        view,
                        o,
                        ZoneRef::Battlefield,
                        Some(origin.id),
                    )? {
                        continue;
                    }
                    let mut iter_eval = *evaluation;
                    iter_eval.event_object = Some(o.id);
                    iter_eval.event_player = Some(o.controller);
                    total = total.saturating_add(self.effects_worth_in(
                        view,
                        effects,
                        &mut iter_eval,
                    )?);
                    evaluation.created_tokens = iter_eval.created_tokens;
                }
                Some(total)
            }
            RepeatDomain::Times(amount) => {
                let n = self.count(view, origin, amount, aim, x)?.clamp(0, 64);
                if n == 0 {
                    return Some(0);
                }
                let base_tokens = evaluation.created_tokens;
                let mut iter_eval = *evaluation;
                let per = self.effects_worth_in(view, effects, &mut iter_eval)?;
                let delta_tokens = iter_eval.created_tokens.saturating_sub(base_tokens);
                evaluation.created_tokens =
                    base_tokens.saturating_add(delta_tokens.saturating_mul(n));
                Some(n.saturating_mul(per))
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn choose_card_worth(
        &self,
        view: &PlayerView,
        chooser: PlayerRel,
        zone: baylee_cards_dsl::ChooseZone,
        filter: &Filter,
        min: u8,
        max: Amount,
        movement: baylee_cards_dsl::ChooseMove,
        then: &[Effect],
        evaluation: &mut Evaluation<'_>,
    ) -> Option<i64> {
        use baylee_cards_dsl::{ChooseMove, ChooseZone};
        if !matches!(chooser, PlayerRel::You) {
            return None;
        }
        let Evaluation { origin, aim, x, .. } = *evaluation;
        let max_n = usize::try_from(self.count(view, origin, max, aim, x)?.max(0)).unwrap_or(0);
        if max_n == 0 {
            return Some(0);
        }
        match zone {
            ChooseZone::Hand(PlayerRel::You) => {
                return self
                    .choose_own_hand_worth(view, filter, min, max_n, movement, then, evaluation);
            }
            ChooseZone::Hand(_)
            | ChooseZone::Found
            | ChooseZone::Remembered
            | ChooseZone::HandOrTargets(_) => return Some(180),
            _ => {}
        }
        let candidates = self.choose_public_candidates(view, zone, filter, origin, aim)?;
        if candidates.is_empty() {
            return Some(0);
        }
        let me = view.seat;
        let mut scores: Vec<i64> = Vec::with_capacity(candidates.len());
        for cand in candidates {
            let move_val = match movement {
                ChooseMove::None
                | ChooseMove::BottomOfLibrary
                | ChooseMove::BottomOfLibraryChosenOrder
                | ChooseMove::BottomOfLibraryRandom => 0,
                ChooseMove::Hand => {
                    if self.hostile(cand.owner, me) {
                        -350
                    } else {
                        350
                    }
                }
                ChooseMove::Battlefield { .. } => {
                    Self::permanent_worth(view, cand) + self.etb_worth(view, cand)
                }
                ChooseMove::TopOfLibrary => {
                    if self.hostile(cand.owner, me) {
                        -150
                    } else {
                        200
                    }
                }
                ChooseMove::Graveyard | ChooseMove::Exile | ChooseMove::ExileLinked => {
                    if matches!(zone, ChooseZone::Battlefield) {
                        self.removal(view, cand)
                    } else if self.hostile(cand.owner, me) {
                        30
                    } else {
                        -30
                    }
                }
            };
            let then_val = if then.is_empty() {
                0
            } else {
                let mut iter_eval = *evaluation;
                iter_eval.event_object = Some(cand.id);
                iter_eval.event_player = Some(cand.controller);
                self.effects_worth_in(view, then, &mut iter_eval)?
            };
            scores.push(move_val.saturating_add(then_val));
        }
        Some(top_score_sum(&mut scores, min, max_n))
    }

    fn choose_public_candidates<'a>(
        &self,
        view: &'a PlayerView,
        zone: baylee_cards_dsl::ChooseZone,
        filter: &Filter,
        origin: Origin<'a>,
        aim: Aim,
    ) -> Option<Vec<&'a PublicObject>> {
        use baylee_cards_dsl::ChooseZone;
        let mut candidates: Vec<&'a PublicObject> = Vec::new();
        match zone {
            ChooseZone::Battlefield => {
                for o in &view.battlefield {
                    if self.filter_matches(
                        filter,
                        view,
                        o,
                        ZoneRef::Battlefield,
                        Some(origin.id),
                    )? {
                        candidates.push(o);
                    }
                }
            }
            ChooseZone::Graveyard(owner_rel) => {
                for p in self.players(view, owner_rel, aim)? {
                    if let Some(gy) = view.graveyards.get(usize::from(p.get())) {
                        for o in gy {
                            if self.filter_matches(
                                filter,
                                view,
                                o,
                                ZoneRef::Graveyard,
                                Some(origin.id),
                            )? {
                                candidates.push(o);
                            }
                        }
                    }
                }
            }
            ChooseZone::Exile(owner_rel) => {
                for p in self.players(view, owner_rel, aim)? {
                    if let Some(ex) = view.exile.get(usize::from(p.get())) {
                        for o in ex {
                            if !o.status.is_face_down()
                                && self.filter_matches(
                                    filter,
                                    view,
                                    o,
                                    ZoneRef::Exile,
                                    Some(origin.id),
                                )?
                            {
                                candidates.push(o);
                            }
                        }
                    }
                }
            }
            ChooseZone::LinkedExile => {
                for &id in origin.object.map_or(&[][..], |o| o.linked_exile.as_slice()) {
                    if let Some(o) = view.object(id)
                        && !o.status.is_face_down()
                        && self.filter_matches(filter, view, o, ZoneRef::Exile, Some(origin.id))?
                    {
                        candidates.push(o);
                    }
                }
            }
            ChooseZone::Hand(_)
            | ChooseZone::Found
            | ChooseZone::Remembered
            | ChooseZone::HandOrTargets(_) => {}
        }
        Some(candidates)
    }

    #[allow(clippy::too_many_arguments)]
    fn choose_own_hand_worth(
        &self,
        view: &PlayerView,
        filter: &Filter,
        min: u8,
        max_n: usize,
        movement: baylee_cards_dsl::ChooseMove,
        then: &[Effect],
        evaluation: &Evaluation<'_>,
    ) -> Option<i64> {
        use baylee_cards_dsl::ChooseMove;
        let me = view.seat;
        let mut hand_scores = Vec::new();
        for h in &view.hand {
            if !hand_matches(filter, h).unwrap_or(true) {
                continue;
            }
            let move_val = match movement {
                ChooseMove::Battlefield { .. } => 220 + i64::from(h.mana_value) * 80,
                ChooseMove::Graveyard | ChooseMove::Exile | ChooseMove::ExileLinked => -120,
                ChooseMove::None
                | ChooseMove::Hand
                | ChooseMove::TopOfLibrary
                | ChooseMove::BottomOfLibrary
                | ChooseMove::BottomOfLibraryChosenOrder
                | ChooseMove::BottomOfLibraryRandom => 0,
            };
            let then_val = if then.is_empty() {
                0
            } else {
                let mut iter_eval = *evaluation;
                iter_eval.event_object = Some(h.id);
                iter_eval.event_player = Some(me);
                self.effects_worth_in(view, then, &mut iter_eval)?
            };
            hand_scores.push(move_val.saturating_add(then_val));
        }
        if hand_scores.is_empty() {
            return Some(0);
        }
        Some(top_score_sum(&mut hand_scores, min, max_n))
    }

    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    fn choose_number_ex_worth(
        &self,
        view: &PlayerView,
        chooser: PlayerRel,
        min: Amount,
        max: Amount,
        pay_cost: Option<baylee_cards_dsl::VariablePayKind>,
        then: &[Effect],
        evaluation: &mut Evaluation<'_>,
    ) -> Option<i64> {
        use baylee_cards_dsl::VariablePayKind;
        let Evaluation { origin, aim, x, .. } = *evaluation;
        let me = view.seat;
        let chooser_seat = *self.players(view, chooser, aim)?.first()?;
        let chooser_hostile = self.hostile(chooser_seat, me);
        let lo = self
            .count_with_chosen(
                view,
                origin,
                min,
                aim,
                x,
                evaluation.chosen_number,
                evaluation.energy_gained,
            )?
            .max(0);
        let raw_hi = self
            .count_with_chosen(
                view,
                origin,
                max,
                aim,
                x,
                evaluation.chosen_number,
                evaluation.energy_gained,
            )?
            .max(0);
        let hi = match pay_cost {
            None => raw_hi.min(20),
            Some(VariablePayKind::Energy) => {
                let base_e = view.seat(chooser_seat).map_or(0, |s| i64::from(s.energy));
                let bonus = if chooser_seat == me {
                    evaluation.energy_gained
                } else {
                    0
                };
                raw_hi.min((base_e + bonus).max(0))
            }
            Some(VariablePayKind::GenericMana) => {
                let pool = view
                    .seat(chooser_seat)
                    .map_or(0, |s| i64::try_from(s.mana_pool.total()).unwrap_or(20));
                raw_hi.min(pool)
            }
            Some(VariablePayKind::Life) => {
                let life = view
                    .seat(chooser_seat)
                    .map_or(0, |s| i64::from(s.life.max(0)));
                let safe = if lo == 0 { (life - 5).max(0) } else { life };
                raw_hi.min(safe)
            }
        };
        if lo > hi {
            return Some(0);
        }
        let target_hint = match aim {
            Aim::Object(id) => view.object(id).and_then(|o| {
                o.toughness
                    .map(|t| i64::from(t.max(1)))
                    .or_else(|| o.loyalty.map(|l| i64::from(l.max(1))))
            }),
            _ => None,
        };
        let mut samples = [
            lo,
            hi,
            3_i64.clamp(lo, hi),
            target_hint.unwrap_or(lo).clamp(lo, hi),
        ];
        samples.sort_unstable();
        let cost_of = |n: i64| -> i64 {
            let raw = match pay_cost {
                None => 0,
                Some(VariablePayKind::Energy) => n * 40,
                Some(VariablePayKind::GenericMana) => n * Self::mana_price(view),
                Some(VariablePayKind::Life) => n * life_price(view, chooser_seat),
            };
            if chooser_hostile { -raw } else { raw }
        };
        if then.is_empty() {
            let pick = if chooser_hostile { lo } else { hi };
            evaluation.chosen_number = Some(pick);
            if pay_cost == Some(VariablePayKind::Energy) && chooser_seat == me {
                evaluation.energy_gained -= pick;
            }
            return Some(-cost_of(pick));
        }
        let mut best: Option<(i64, i64, Evaluation<'_>)> = None;
        let mut prev: Option<i64> = None;
        for n in samples {
            if prev == Some(n) {
                continue;
            }
            prev = Some(n);
            let mut sub = *evaluation;
            sub.chosen_number = Some(n);
            if pay_cost == Some(VariablePayKind::Energy) && chooser_seat == me {
                sub.energy_gained -= n;
            }
            let val = self.effects_worth_in(view, then, &mut sub)? - cost_of(n);
            let better = match best {
                None => true,
                Some((cur, _, _)) => {
                    if chooser_hostile {
                        val < cur
                    } else {
                        val > cur
                    }
                }
            };
            if better {
                best = Some((val, n, sub));
            }
        }
        let (best_val, _, best_eval) = best?;
        *evaluation = best_eval;
        Some(best_val)
    }

    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools)]
    fn move_attachment_worth(
        &self,
        view: &PlayerView,
        attachment: TargetSpec,
        recipient_filter: &Filter,
        must_change_recipient: bool,
        optional: bool,
        then_if_moved: &[Effect],
        evaluation: &mut Evaluation<'_>,
    ) -> Option<i64> {
        use baylee_core::generated::subtypes;
        use baylee_core::types::TargetSide;
        let Evaluation { origin, aim, .. } = *evaluation;
        let me = view.seat;
        let att_obj = match attachment {
            TargetSpec::ThisObject => origin.object,
            TargetSpec::EventObject => evaluation.event_object.and_then(|id| view.object(id)),
            _ => match aim {
                Aim::Object(id) => view.object(id),
                _ => None,
            },
        }?;
        let current_host = att_obj.attached_to.and_then(|id| view.object(id));
        let is_aura = att_obj.subtypes.contains(subtypes::enchantment::AURA);
        let is_equip = att_obj.subtypes.contains(subtypes::artifact::EQUIPMENT);
        let aura_harmful = is_aura
            && baylee_engine::target_side::aura_side(crate::activate::printed_list(att_obj))
                .is_some_and(|side| side == TargetSide::Harmful);

        let aura_score = |host: &PublicObject| -> i64 {
            let base = Self::permanent_worth(view, host) / 2;
            let hostile = self.hostile(host.controller, me);
            if aura_harmful {
                if hostile { base } else { -base }
            } else if hostile {
                -base
            } else {
                base
            }
        };

        let mut best_delta: Option<i64> = None;
        for cand in &view.battlefield {
            if cand.id == att_obj.id {
                continue;
            }
            if must_change_recipient && att_obj.attached_to == Some(cand.id) {
                continue;
            }
            if is_equip && !cand.types.contains(TypeSet::CREATURE) {
                continue;
            }
            if !self
                .filter_matches(
                    recipient_filter,
                    view,
                    cand,
                    ZoneRef::Battlefield,
                    Some(origin.id),
                )
                .unwrap_or(false)
            {
                continue;
            }
            let actually_moves = att_obj.attached_to != Some(cand.id);
            let move_delta = if is_equip {
                self.attach(
                    view,
                    Origin {
                        id: att_obj.id,
                        object: Some(att_obj),
                    },
                    cand,
                )
            } else if is_aura {
                if actually_moves {
                    aura_score(cand) - current_host.map_or(0, aura_score)
                } else {
                    0
                }
            } else {
                0
            };
            let rider = if actually_moves && !then_if_moved.is_empty() {
                let mut sub = *evaluation;
                self.effects_worth_in(view, then_if_moved, &mut sub)?
            } else {
                0
            };
            let total = move_delta.saturating_add(rider);
            best_delta = Some(best_delta.map_or(total, |cur| cur.max(total)));
        }
        let Some(delta) = best_delta else {
            return Some(0);
        };
        Some(if optional { delta.max(0) } else { delta })
    }
}

fn top_score_sum(scores: &mut [i64], min: u8, max_n: usize) -> i64 {
    scores.sort_unstable_by_key(|&v| std::cmp::Reverse(v));
    let take_max = max_n.min(scores.len());
    let take_min = usize::from(min).min(take_max);
    let mut total = 0_i64;
    for (i, &val) in scores.iter().take(take_max).enumerate() {
        if i < take_min || val > 0 {
            total = total.saturating_add(val);
        }
    }
    total
}

/// A stable order for ties: objects before players, each by handle.
/// Whether `effects` do no more than give the object at hand keywords for good.
fn only_grants_lasting_keywords(effects: &[Effect]) -> bool {
    !effects.is_empty()
        && effects.iter().all(|effect| {
            matches!(
                effect,
                Effect::PumpEventObject {
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    duration: baylee_cards_dsl::Duration::Indefinitely,
                    ..
                }
            )
        })
}

fn aim_key(aim: Aim) -> (u8, u64) {
    match aim {
        Aim::Object(id) => (0, u64::from(id.slot())),
        Aim::Player(p) => (1, u64::from(p.get())),
        Aim::Source | Aim::Nothing => (2, 0),
    }
}

/// A land to whoever controls it: a mana a turn, worth more the fewer lands
/// they have, and — with `uses` — more again for doing anything besides.
fn land_worth(view: &PlayerView, o: &PublicObject, uses: bool) -> i64 {
    let lands = view
        .battlefield_of(o.controller)
        .filter(|l| l.types.contains(TypeSet::LAND))
        .count();
    let scarcity = match lands {
        0..=3 => 300,
        4 => 200,
        5 => 100,
        _ => 0,
    };
    let utility = uses
        && printed_list(o).iter().any(|a| match a {
            AbilityDef::Activated { mana_ability, .. }
            | AbilityDef::ActivatedConditional { mana_ability, .. } => !mana_ability,
            AbilityDef::Triggered { .. } | AbilityDef::Static(_) => true,
            _ => false,
        });
    150 + scarcity + if utility { 250 } else { 0 }
}

/// Whether what is created after a yes to `offer` is worth more than what is
/// created after a no, the other replacements of the same tokens counted in
/// both. `chosen` is what a copy of the permanent chosen with it is worth.
pub(crate) fn better_instead(view: &PlayerView, offer: &OfferedTokens, chosen: i64) -> bool {
    let worth = |tokens: &[(OfferedToken, u32)]| {
        tokens.iter().fold(0_i64, |sum, &(kind, count)| {
            let each = match kind {
                OfferedToken::Def(token) => token_worth(token),
                OfferedToken::Card(card, face) => view
                    .battlefield
                    .iter()
                    .find(|o| o.rules.is_some_and(|r| (r.card, r.face) == (card, face)))
                    .map_or(ORDINARY_BODY, |o| crate::copying::worth(view, o, &[])),
                OfferedToken::Chosen => chosen,
                OfferedToken::Unnamed => ORDINARY_BODY,
            };
            sum.saturating_add(each.saturating_mul(i64::from(count)))
        })
    };
    worth(&offer.accepted) > worth(&offer.declined)
}

/// A creature token nothing is known about.
const ORDINARY_BODY: i64 = 450;

/// A token as a permanent: its body, or a small floor for one without.
fn token_worth(token: &baylee_cards_dsl::TokenDef) -> i64 {
    let body = i64::from(token.power.unwrap_or(0).max(0)) * 110
        + i64::from(token.toughness.unwrap_or(0).max(0)) * 30;
    150 + body.max(if token.abilities.is_empty() { 0 } else { 100 })
}

/// Whether a card in hand matches a cost's filter, for the filters a hand
/// card can answer from its types alone; `None` for anything else.
pub(crate) fn hand_matches(filter: &Filter, h: &baylee_view::HandObject) -> Option<bool> {
    Some(match filter {
        Filter::Any => true,
        Filter::HasType(t) => h.types.intersects(*t),
        Filter::LacksType(t) => !h.types.intersects(*t),
        Filter::And(parts) => {
            for f in *parts {
                if !hand_matches(f, h)? {
                    return Some(false);
                }
            }
            true
        }
        Filter::Or(parts) => {
            for f in *parts {
                if hand_matches(f, h)? {
                    return Some(true);
                }
            }
            false
        }
        Filter::Not(inner) => !hand_matches(inner, h)?,
        _ => return None,
    })
}

/// What a trigger that a permanent's exile sets off watches: "is exiled from
/// the battlefield", "dies or is put into exile" and "leaves the battlefield
/// without dying".
fn watches_exile(trigger: &Trigger) -> Option<&'static Filter> {
    match trigger {
        Trigger::ExiledFromBattlefield(filter) | Trigger::DiesOrExiled(filter) => Some(filter),
        Trigger::LeavesBattlefieldTo { to, filter } if to.contains(&ZoneRef::Exile) => Some(filter),
        _ => None,
    }
}

/// The counters the ability of `source` that resolves is about, off its row
/// on the stack. A target is chosen before there is one: most often what was
/// put is a +1/+1 counter.
fn just_put(view: &PlayerView, source: ObjectId, one_of_each: bool) -> Vec<(CounterKind, i64)> {
    let row = view.stack.last().filter(|row| {
        matches!(
            row.stack_item,
            Some(baylee_view::StackItem::Ability { source: from, .. }) if from == source
        )
    });
    match row {
        Some(row) if !row.counters.is_empty() => row
            .counters
            .iter()
            .filter_map(|entry| {
                let n = if one_of_each { 1 } else { entry.count };
                Some((counter_from_view(entry.kind)?, i64::from(n)))
            })
            .collect(),
        _ => vec![(CounterKind::P1P1, 1)],
    }
}
