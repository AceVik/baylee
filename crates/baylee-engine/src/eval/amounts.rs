//! Amounts: what a DSL `Amount` counts on the current state.

use super::{damage_this_turn, live_context, matches_with_context};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::{Zone, ZoneLocation};
use baylee_cards_dsl::{Amount, CounterKind, Filter, ZoneSel};
use baylee_core::ids::{ObjectId, PlayerId};

/// Equipment an attacking creature wore when it left. The equipment can
/// still be in play, detached or worn by someone else (CR 608.2h).
pub(crate) fn departed_equipment(
    amount: &Amount,
    state: &GameState,
    source: ObjectId,
    version: Option<u32>,
) -> Option<u32> {
    use baylee_core::generated::subtypes::artifact::EQUIPMENT;
    // COMPAT(rules_revision 9): only live attachments were counted.
    if state.rules_revision < 9 {
        return None;
    }
    let (filter, greatest) = match amount {
        Amount::CountOf {
            filter,
            zone: ZoneSel::Battlefield,
        } => (*filter, false),
        Amount::GreatestManaValueAmong(filter) => (*filter, true),
        _ => return None,
    };
    if !matches!(
        filter,
        Filter::And([Filter::HasSubtype(EQUIPMENT), Filter::AttachedToSource])
    ) {
        return None;
    }
    let version = version?;
    if state.object(source).is_some_and(|o| o.version == version) {
        return None;
    }
    let worn = state.journal.departure_attachments(source, version)?;
    let equipment = worn.iter().filter_map(|&id| {
        let chars = state.last_known_characteristics(id).or_else(|| {
            state
                .object_or_departed(id)
                .map(crate::object::GameObject::characteristics)
        })?;
        chars
            .subtypes
            .contains(EQUIPMENT)
            .then(|| chars.mana_value())
    });
    Some(if greatest {
        equipment.max().unwrap_or(0)
    } else {
        u32::try_from(equipment.count()).unwrap_or(u32::MAX)
    })
}

/// "The tapped creature's power" (station, CR 702.184a): the permanent the
/// payment of `paid_on`'s cost tapped, at its power now if it is still on
/// the battlefield as that object, and as it last existed there otherwise
/// (CR 608.2h). Negative power puts no counters (CR 107.1b); nothing
/// tapped, 0.
#[must_use]
pub fn tapped_power(state: &GameState, paid_on: ObjectId) -> u32 {
    let Some((tapped, version)) = state
        .object(paid_on)
        .and_then(|o| o.paid.as_ref())
        .and_then(|p| p.tapped)
    else {
        return 0;
    };
    let power = state
        .object(tapped)
        .filter(|o| o.zone == crate::zone::Zone::Battlefield && o.version == version)
        .map(|o| o.characteristics().power.unwrap_or(0))
        .or_else(|| {
            state
                .ltb_powers
                .iter()
                .find(|(id, _)| *id == tapped)
                .map(|(_, power)| *power)
        })
        .unwrap_or(0);
    u32::try_from(power.max(0)).unwrap_or(0)
}

/// Units of snow mana spent on `object` (either via live `PaidRecord` on the
/// stack or via `Rider::SnowManaSpent` carried onto a permanent or trigger,
/// `CR 107.4h`, `CR 400.7d`, `CR 608.2h`).
#[must_use]
pub(crate) fn object_snow_mana_spent(object: &crate::object::GameObject) -> u32 {
    object
        .paid
        .as_ref()
        .map(|p| p.snow_mana_spent())
        .or_else(|| {
            object.riders.iter().find_map(|r| match r {
                crate::object::Rider::SnowManaSpent(n) => Some(*n),
                _ => None,
            })
        })
        .unwrap_or(0)
}

/// Units of snow mana spent on `source` (reading the exact incarnation via
/// `damage_source` when `source_version` is given so resolution-time
/// intervening-`if` checks see LKI after departure, `CR 107.4h`, `CR 400.7`,
/// `CR 603.4`, `CR 608.2h`, `CR 113.7a`).
#[must_use]
pub(crate) fn snow_mana_spent_on(
    state: &GameState,
    source: ObjectId,
    source_version: Option<u32>,
) -> u32 {
    state
        .damage_source(source, source_version)
        .map_or(0, object_snow_mana_spent)
}

/// Units of Treasure-produced mana spent on `source` (`CR 106.12`, `CR 400.7d`,
/// `CR 608.2h`), reading either live `PaidRecord` or `Rider::TreasureManaSpent`.
#[must_use]
pub(crate) fn treasure_mana_spent_on(
    state: &GameState,
    source: ObjectId,
    source_version: Option<u32>,
) -> u32 {
    let Some(obj) = state
        .damage_source(source, source_version)
        .or_else(|| state.object_or_departed(source))
    else {
        return 0;
    };
    if let Some(paid) = obj.paid.as_ref() {
        return crate::mana_provenance::paid_treasure_mana_count(state, paid);
    }
    obj.treasure_mana_spent_count()
}

/// Total mana spent to cast `source` (`CR 601.2h`, `CR 400.7`, `CR 608.2h`),
/// reading either `source`'s live `PaidRecord` on the stack or, for a permanent
/// that entered from a cast spell, the stack incarnation immediately preceding
/// its battlefield arrival. When `source_version` is provided, reads that exact
/// incarnation (via LKI after departure) rather than any later object reusing
/// `source`'s handle. Returns `0` when that incarnation was not cast.
#[must_use]
pub(crate) fn mana_spent_on(
    state: &GameState,
    source: ObjectId,
    source_version: Option<u32>,
) -> u32 {
    if let Some(version) = source_version {
        let Some(obj) = state.damage_source(source, Some(version)) else {
            return 0;
        };
        if let Some(paid) = obj.paid.as_ref() {
            return paid.mana_spent;
        }
        if obj.cast_history.caster().is_none() || version == 0 {
            return 0;
        }
        return state
            .source_object(baylee_core::ids::DamageSourceRef {
                object: source,
                version: version - 1,
            })
            .filter(|prev| prev.zone == crate::zone::Zone::Stack)
            .and_then(|prev| prev.paid.as_ref())
            .map_or(0, |p| p.mana_spent);
    }
    if let Some(paid) = state.object(source).and_then(|o| o.paid.as_ref()) {
        return paid.mana_spent;
    }
    let Some(bf_version) = super::last_battlefield_version(state, source) else {
        return 0;
    };
    let entered_from_cast = state
        .source_object(baylee_core::ids::DamageSourceRef {
            object: source,
            version: bf_version,
        })
        .is_some_and(|perm| perm.cast_history.caster().is_some());
    if !entered_from_cast || bf_version == 0 {
        return 0;
    }
    state
        .source_object(baylee_core::ids::DamageSourceRef {
            object: source,
            version: bf_version - 1,
        })
        .filter(|prev| prev.zone == crate::zone::Zone::Stack)
        .and_then(|prev| prev.paid.as_ref())
        .map_or(0, |p| p.mana_spent)
}

/// Units of `color` mana spent to cast `object` (`CR 601.2h`, `CR 400.7d`).
#[must_use]
pub(crate) fn object_mana_color_spent(
    object: &crate::object::GameObject,
    color: baylee_core::mana::ManaColor,
) -> u32 {
    if let Some(paid) = &object.paid {
        return paid.mana_types_spent[color.index()];
    }
    object
        .riders
        .iter()
        .find_map(|r| match r {
            crate::object::Rider::ManaTypesSpent(types) => Some(u32::from(types[color.index()])),
            _ => None,
        })
        .unwrap_or(0)
}

/// Units of `color` mana spent to cast `source` (`CR 601.2h`, `CR 400.7`,
/// `CR 603.4`, `CR 608.2h`, `CR 113.7a`), reading the exact incarnation via
/// `damage_source` when `source_version` is given.
#[must_use]
pub(crate) fn mana_color_spent_on(
    state: &GameState,
    source: ObjectId,
    source_version: Option<u32>,
    color: baylee_core::mana::ManaColor,
) -> u32 {
    state
        .damage_source(source, source_version)
        .map_or(0, |o| object_mana_color_spent(o, color))
}

/// Distinct colors of mana (`0..=5`; colorless is not a color, `CR 105.4`) spent
/// to cast `object` (`CR 207.2c` converge, `CR 601.2h`, `CR 400.7d`).
#[must_use]
pub(crate) fn object_colors_of_mana_spent(object: &crate::object::GameObject) -> u32 {
    if let Some(paid) = &object.paid {
        return u32::from(paid.colors_spent.len());
    }
    object
        .riders
        .iter()
        .find_map(|r| match r {
            crate::object::Rider::ManaTypesSpent(types) => Some(
                u32::try_from(
                    baylee_cards_dsl::ALL_MANA_COLORS
                        .iter()
                        .filter(|c| types[c.index()] > 0)
                        .count(),
                )
                .unwrap_or(0),
            ),
            _ => None,
        })
        .unwrap_or(0)
}

/// Distinct colors of mana (`0..=5`) spent to cast `source` (`CR 207.2c`,
/// `CR 400.7`, `CR 603.4`, `CR 608.2h`, `CR 113.7a`), reading the exact
/// incarnation via `damage_source` when `source_version` is given.
#[must_use]
pub(crate) fn colors_of_mana_spent_on(
    state: &GameState,
    source: ObjectId,
    source_version: Option<u32>,
) -> u32 {
    state
        .damage_source(source, source_version)
        .map_or(0, object_colors_of_mana_spent)
}

/// Number of creatures tapped via convoke to cast `object` (`CR 702.51a`, `CR 400.7d`).
#[must_use]
pub(crate) fn object_convoked_count(object: &crate::object::GameObject) -> u32 {
    object
        .riders
        .iter()
        .find_map(|r| match r {
            crate::object::Rider::ConvokedCount(n) => Some(u32::from(*n)),
            _ => None,
        })
        .unwrap_or(0)
}

/// Number of creatures tapped via convoke to cast `source` (`CR 702.51a`,
/// `CR 400.7`, `CR 603.4`, `CR 608.2h`, `CR 113.7a`), reading the exact
/// incarnation via `damage_source` when `source_version` is given.
#[must_use]
pub(crate) fn convoked_count_on(
    state: &GameState,
    source: ObjectId,
    source_version: Option<u32>,
) -> u32 {
    state
        .damage_source(source, source_version)
        .map_or(0, object_convoked_count)
}

/// Number of permanents sacrificed as `source` entered the battlefield
/// (`EnterModifier::Devour` / `SacrificeForPowerToughness`, `CR 702.82b`).
#[must_use]
pub(crate) fn entry_sacrifices_on(state: &GameState, source: ObjectId) -> u32 {
    state.object_or_departed(source).map_or(0, |object| {
        object
            .riders
            .iter()
            .find_map(|r| match r {
                crate::object::Rider::EntrySacrifices(n) => Some(*n),
                _ => None,
            })
            .unwrap_or(0)
    })
}

/// Power of the permanent beheld or card revealed from hand to pay `source`'s
/// cost (`Amount::BeheldOrRevealedPower`, `CR 608.2h`, *Dragon's Fire*): if a
/// battlefield permanent was beheld and is still that exact incarnation on the
/// battlefield, reads its current projected power; if it left the battlefield,
/// reads its battlefield LKI power; otherwise reads the power snapshot recorded
/// when the cost was paid. Negative power clamps to `0` (`CR 107.1b`).
#[must_use]
pub fn beheld_or_revealed_power(
    state: &GameState,
    source: ObjectId,
    source_version: Option<u32>,
) -> u32 {
    let Some((bf_ref, saved)) = state
        .damage_source(source, source_version)
        .or_else(|| state.object_or_departed(source))
        .and_then(|obj| {
            obj.riders.iter().find_map(|r| match *r {
                crate::object::Rider::BeheldCostPower(src, power, _) => Some((src, power)),
                _ => None,
            })
        })
    else {
        return 0;
    };
    let power = if let Some(bf) = bf_ref {
        state
            .object(bf.object)
            .filter(|o| o.zone == crate::zone::Zone::Battlefield && o.version == bf.version)
            .map(|o| i32::from(o.characteristics().power.unwrap_or(0)))
            .or_else(|| {
                state
                    .ltb_versions
                    .iter()
                    .any(|&(lid, lver)| lid == bf.object && lver == bf.version)
                    .then(|| {
                        state
                            .ltb_powers
                            .iter()
                            .find(|(id, _)| *id == bf.object)
                            .map(|(_, p)| i32::from(*p))
                    })
                    .flatten()
            })
            .unwrap_or(saved)
    } else {
        saved
    };
    u32::try_from(power.max(0)).unwrap_or(0)
}

/// Mana value of the permanent beheld or card revealed from hand to pay
/// `source`'s cost (`Amount::BeheldOrRevealedManaValue`, `CR 608.2h`, `CR 202.3`).
#[must_use]
pub fn beheld_or_revealed_mana_value(
    state: &GameState,
    source: ObjectId,
    source_version: Option<u32>,
) -> u32 {
    let Some((bf_ref, saved)) = state
        .damage_source(source, source_version)
        .or_else(|| state.object_or_departed(source))
        .and_then(|obj| {
            obj.riders.iter().find_map(|r| match *r {
                crate::object::Rider::BeheldCostPower(src, _, mv) => Some((src, mv)),
                _ => None,
            })
        })
    else {
        return 0;
    };
    if let Some(bf) = bf_ref
        && let Some(o) = state
            .object(bf.object)
            .filter(|o| o.zone == crate::zone::Zone::Battlefield && o.version == bf.version)
    {
        return o.characteristics().mana_value();
    }
    saved
}

const MAX_AMOUNT_EVAL_DEPTH: u8 = 16;

thread_local! {
    static AMOUNT_EVAL_DEPTH: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

struct AmountEvalDepthGuard;

impl AmountEvalDepthGuard {
    fn enter() -> Option<Self> {
        AMOUNT_EVAL_DEPTH.with(|depth| {
            let current = depth.get();
            if current >= MAX_AMOUNT_EVAL_DEPTH {
                return None;
            }
            depth.set(current + 1);
            Some(Self)
        })
    }
}

impl Drop for AmountEvalDepthGuard {
    fn drop(&mut self) {
        AMOUNT_EVAL_DEPTH.with(|depth| {
            depth.set(depth.get().saturating_sub(1));
        });
    }
}

/// Evaluates an [`Amount`].
#[must_use]
pub fn amount(
    amount: &Amount,
    state: &GameState,
    you: PlayerId,
    this: ObjectId,
    x: Option<u32>,
) -> u32 {
    amount_with_context(amount, state, you, live_context(state, this), x)
}

/// Evaluate an amount using the captured semantic text for its nested filters.
#[must_use]
pub fn amount_with_context(
    amount: &Amount,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    x: Option<u32>,
) -> u32 {
    amount_with_version(amount, state, you, context, x, None)
}

/// Evaluate an amount using captured semantic text and an optional exact source
/// incarnation (CR 400.7 / CR 608.2h for intervening-`if` resolution checks
/// after the source has departed).
#[must_use]
pub(crate) fn amount_with_version(
    amount: &Amount,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    x: Option<u32>,
    source_version: Option<u32>,
) -> u32 {
    amount_with_event_amount(amount, state, you, context, x, source_version, None)
}

/// Evaluate an amount using captured semantic text, an optional exact source
/// incarnation (CR 400.7 / CR 608.2h), and an optional captured trigger event
/// amount (CR 603.4 / CR 603.12).
#[must_use]
#[allow(clippy::too_many_lines)] // One arm per `Amount` variant; splitting it hides the match.
pub(crate) fn amount_with_event_amount(
    amount: &Amount,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    x: Option<u32>,
    source_version: Option<u32>,
    event_amount: Option<u32>,
) -> u32 {
    let Some(_guard) = AmountEvalDepthGuard::enter() else {
        return 0;
    };
    let this = context.source;
    if let Some(value) = departed_equipment(amount, state, this, source_version) {
        return value;
    }
    let eval_nested = |inner: &Amount| {
        amount_with_event_amount(inner, state, you, context, x, source_version, event_amount)
    };
    match amount {
        Amount::Fixed(n) | Amount::NegXFixed(n) => *n,
        Amount::CreaturesEnteredUnderYourControlThisTurn => state.per_turn.creatures_entered
            .get(usize::from(you.get())).copied().unwrap_or(0),
        Amount::X | Amount::NegX => x.unwrap_or(0),
        Amount::TimesKicked => state
            .object(this)
            .map_or(0, |object| u32::from(object.times_kicked)),
        Amount::XIfSourceWasForetold { otherwise } => {
            if state.object(this).is_some_and(|object| {
                object
                    .riders
                    .iter()
                    .any(|rider| matches!(rider, crate::object::Rider::Foretold { .. }))
            }) {
                x.unwrap_or(0)
            } else {
                *otherwise
            }
        }
        // The magnitude, like every other arm here: the sign is
        // `Amount::is_negative`'s question and no caller of this reads one.
        Amount::Negated(inner) => eval_nested(inner),
        Amount::Plus { base, offset } => eval_nested(base).saturating_add(*offset),
        Amount::SaturatingSub { base, subtract } => eval_nested(base).saturating_sub(*subtract),
        Amount::ConstantMinus { constant, subtract } => constant.saturating_sub(eval_nested(subtract)),
        Amount::GreatestCommanderManaValue => greatest_commander_mana_value(state, you),
        Amount::HandSize(who) => super::players_for_source(*who, state, you, Some(context.source))
            .and_then(|p| p.first().copied())
            .map_or(0, |p| {
                u32::try_from(state.zones.list(ZoneLocation::Hand(p)).len()).unwrap_or(u32::MAX)
            }),
        Amount::LifeTotal(who) => super::players_for_source(*who, state, you, Some(context.source))
            .and_then(|p| p.first().copied())
            .map_or(0, |p| u32::try_from(state.players[usize::from(p.get())].life).unwrap_or(0)),
        Amount::StartingLifeTotal(who) => {
            super::players_for_source(*who, state, you, Some(context.source))
                .and_then(|p| p.first().copied())
                .map_or(0, |p| {
                    u32::try_from(state.players[usize::from(p.get())].starting_life).unwrap_or(0)
                })
        }
        Amount::LifeGainedThisTurn(who) => {
            super::players_for_source(*who, state, you, Some(context.source))
                .and_then(|p| p.first().copied())
                .map_or(0, |p| {
                    state
                        .per_turn
                        .life_gained_amount
                        .get(usize::from(p.get()))
                        .copied()
                        .unwrap_or(0)
                })
        }
        Amount::ControlledCount { who, filter } => {
            super::players_for_source(*who, state, you, Some(context.source))
                .and_then(|p| p.first().copied())
                .map_or(0, |controller| {
                    count_controlled_by(state, controller, you, filter, context)
                })
        }
        Amount::StartingDeckSize(who) => {
            super::players_for_source(*who, state, you, Some(context.source))
                .and_then(|p| p.first().copied())
                .map_or(0, |p| state.players[usize::from(p.get())].starting_deck)
        }
        Amount::LibrarySize(who) => {
            super::players_for_source(*who, state, you, Some(context.source))
                .and_then(|p| p.first().copied())
                .map_or(0, |p| {
                    u32::try_from(state.zones.list(ZoneLocation::Library(p)).len())
                        .unwrap_or(u32::MAX)
                })
        }
        Amount::Half { base, round_up } => {
            let n = eval_nested(base);
            if *round_up { n.div_ceil(2) } else { n / 2 }
        }
        Amount::Divided { base, divisor, round_up } => {
            let n = eval_nested(base);
            if *round_up { n.div_ceil(divisor.get()) } else { n / divisor.get() }
        }
        Amount::Times { base, factor } => eval_nested(base).saturating_mul(*factor),
        Amount::Sum { left, right } => eval_nested(left).saturating_add(eval_nested(right)),
        Amount::Difference { left, right } => eval_nested(left).saturating_sub(eval_nested(right)),
        Amount::Players(who) => super::players_for_source(*who, state, you, Some(context.source))
            .map_or(0, |seats| u32::try_from(seats.len()).unwrap_or(u32::MAX)),
        Amount::PlayersWho(who, what) => {
            u32::try_from(super::players_who(*who, *what, state, you, context)).unwrap_or(u32::MAX)
        }
        Amount::DoubleX => x.unwrap_or(0).saturating_mul(2),
        Amount::XPlusCommanderCasts => {
            x.unwrap_or(0)
                + state
                    .commander_casts
                    .get(you.get() as usize)
                    .copied()
                    .unwrap_or(0)
        }
        Amount::DistinctColorsAmong(filter) => distinct_colors(state, you, filter, context),
        Amount::ExtraTurnsBegun => state.game_facts.extra_turns_begun(you),
        Amount::BasicLandTypesAmong(filter) => basic_land_types(state, you, filter, context),
        Amount::SubtypesAmong { kind, filter } => subtypes_of_kind(
            *kind,
            state
                .battlefield_seen()
                .filter_map(|id| state.object(id))
                .filter(|object| matches_with_context(filter, state, object, you, context)),
        ),
        Amount::BlockersBeyondFirst => {
            u32::try_from(state.combat.blocker_count(this).saturating_sub(1)).unwrap_or(u32::MAX)
        }
        Amount::SourcePower => super::source_power(state, this).map_or(0, |p| p.max(0) as u32),
        Amount::SourceToughness => {
            super::source_toughness(state, this).map_or(0, |t| t.max(0) as u32)
        }
        Amount::DiscardedManaValue => state
            .zones
            .list(crate::zone::ZoneLocation::Stack)
            .last()
            .and_then(|&top| state.object(top))
            .filter(|stack_obj| {
                stack_obj.id == this || stack_obj.ability.is_some_and(|loc| loc.source == this)
            })
            .and_then(|stack_obj| stack_obj.paid.as_ref())
            .map_or(0, |paid| {
                paid.discarded
                    .iter()
                    .filter_map(|&card| state.source_object(card))
                    .fold(0u32, |acc, obj| {
                        acc.saturating_add(obj.characteristics().mana_value())
                    })
            }),
        Amount::CountersOnYou(kind) => state.players[usize::from(you.get())]
            .counters()
            .into_iter()
            .find_map(|(k, n)| (k == *kind).then_some(u32::from(n)))
            .unwrap_or(0),
        Amount::CountersOnSource(kind) => source_object_for_version(state, this, source_version)
            .map_or(0, |o| u32::from(o.counters.get(*kind))),
        Amount::TotalCountersOnSource => source_object_for_version(state, this, source_version)
            .map_or(0, |object| object.counters.count(None)),
        Amount::DistinctCounterKindsOnSource => {
            source_object_for_version(state, this, source_version).map_or(0, |o| {
                u32::try_from(o.counters.iter().filter(|&(_, n)| n > 0).count()).unwrap_or(u32::MAX)
            })
        }
        Amount::HighestOpponentHandSize => highest_opponent_hand_size(state, you),
        Amount::EnteredThisTurn {
            filter,
            from,
            to,
            owner_or_ctrl,
            exclude_source,
        } => super::players_for_source(*owner_or_ctrl, state, you, Some(context.source))
            .map_or(0, |seats| {
                entered_this_turn_for_seats(
                    state,
                    you,
                    context,
                    filter,
                    *from,
                    *to,
                    &seats,
                    *exclude_source,
                    source_version,
                )
            }),
        Amount::SpellsCastMatchingThisTurn { filter, caster } => {
            super::players_for_source(*caster, state, you, Some(context.source))
                .map_or(0, |seats| {
                    spells_cast_matching_for_seats(state, you, context, filter, &seats)
                })
        }
        Amount::OtherSpellsCastThisTurn { filter, caster } => {
            super::players_for_source(*caster, state, you, Some(context.source))
                .map_or(0, |seats| {
                    other_spells_cast_for_seats(
                        state,
                        you,
                        context,
                        source_version,
                        filter,
                        &seats,
                    )
                })
        }
        Amount::DistinctCardTypesCastThisTurn(who) => {
            super::players_for_source(*who, state, you, Some(context.source))
                .map_or(0, |seats| distinct_card_types_cast_for_seats(state, &seats))
        }
        Amount::CreaturesAttackedThisTurn { filter, controller } => {
            super::players_for_source(*controller, state, you, Some(context.source))
                .map_or(0, |seats| {
                    creatures_attacked_for_seats(state, you, context, filter, &seats)
                })
        }
        Amount::DistinctManaValuesInZone { zone, filter } => {
            distinct_mana_values_in_zone(filter, *zone, state, you, context)
        }
        Amount::DistinctNames { zone, filter } => {
            distinct_names_in_zone(filter, *zone, state, you, context)
        }
        // Captured trigger event amount (CR 603.4 / CR 603.12): on a reflexive
        // triggered ability armed from a `ThisWay` event, `event_amount` holds
        // the creating resolution's count so both the arm-time check and the
        // resolution-time CR 603.4 recheck read the arming resolution's action,
        // never 0 and never the reflexive ability's own resolution.
        //
        // The captured count is the one the reflexive ability's own `when`
        // counted (`reflexive::arm_general`), so every `ThisWay` here reads
        // that one: a condition that named a different "this way" (milled
        // creature cards under a `when` of any milled card) would read the
        // wrong number. No card does (Kraven's Last Hunt and The Last Ronin
        // name their `when`'s own count, 28.11.2026); one that does needs the
        // resolution's journal kept for its condition instead.
        Amount::EventAmount => event_amount.or(context.event_amount).unwrap_or(0),
        Amount::ThisWay(_)
        | Amount::ThisWayBy { .. }
        | Amount::PlayersThisWay(_)
        | Amount::HighestThisWay(_) => event_amount.unwrap_or(0),
        Amount::EventManaValue => context.event_mana_value.unwrap_or(0),
        // Resolved in resolve.rs, which has the stack object these read.
        Amount::DevotionToManaColor
        | Amount::TargetPower
        | Amount::TargetToughness
        | Amount::TargetCmc
        | Amount::TotalTargetsManaValue
        | Amount::TargetManaSpentToCast
        | Amount::EventLastToughness
        | Amount::EventPower
        | Amount::EventCounters(_)
        | Amount::EventCountersTotal
        | Amount::EventManaSpentToCast
        | Amount::EventColors
        | Amount::EventManaSymbols(_)
        | Amount::LastDieRoll
        | Amount::CoinsWonThisResolution
        | Amount::TargetsPutIntoGraveyard
        // A payment's sacrifices, read off the stack object
        // (`resolve::amount2`).
        | Amount::SacrificedTotalPower
        | Amount::SacrificedTotalToughness
        | Amount::SacrificedTotalManaValue
        | Amount::SacrificedDistinctColors
        | Amount::ResolutionAccumulatedNumber
        | Amount::LastDiceEvenCount
        | Amount::LastDiceOddCount
        | Amount::LastDiceMaxFaceCount
        | Amount::LastDiceDistinctCount => 0,
        Amount::ResolutionChosenNumber => state
            .resolution_chosen_number
            .filter(|(src, _)| *src == this)
            .map_or(0, |(_, n)| n),
        Amount::RememberedCount
        | Amount::RememberedManaValue
        | Amount::RememberedPower
        | Amount::RememberedToughness => {
            let rem = state
                .resolution_remembered
                .as_ref()
                .filter(|(src, _)| *src == this)
                .map(|(_, r)| r.as_ref());
            crate::resolve::remembered_amount(amount, rem)
        }
        Amount::DamageThisTurn { to, by, combat } => {
            damage_this_turn(state, you, context, *to, by, *combat)
        }
        // The object the payment wrote it on. A resolution asks
        // `resolve::amount2`, which reads the stack object: an activated
        // ability's source is the permanent and its payment is on the
        // ability. Here, with no resolution, `this` is all there is, which
        // answers for a spell (its own source) and 0 for anything else.
        Amount::SacrificedManaValue | Amount::SacrificedPower | Amount::SacrificedToughness => {
            crate::resolve::sacrificed_amount(state.object(this), amount)
        }
        Amount::ManaSpentToCast => mana_spent_on(state, this, source_version),
        Amount::ManaTypeSpentOnX(color) => state
            .object(this)
            .and_then(|o| o.paid.as_ref())
            .map_or(0, |p| p.mana_types_spent_on_x[color.index()]),
        Amount::TappedPower => tapped_power(state, this),
        Amount::CreaturesDiedThisTurn => state.per_turn.creatures_died,
        Amount::UntappedLandsAtTurnStart => if let Some(start) = state.member_start(state.active_subject()) {
            start.lands
        } else if state.active_subject() == state.turn.active {
            state.per_turn.untapped_lands_at_start
        } else {
            state.per_turn.other_head.untapped_lands_at_start
        },
        Amount::DamageDealtToYouThisTurn => state
            .per_turn
            .damage_dealt_to
            .get(you.get() as usize)
            .copied()
            .unwrap_or(0),
        Amount::CountOf { filter, zone } => count_in_zone(filter, *zone, state, you, context),
        Amount::OpponentsLifeLostThisTurn => opponents_life_lost(state, you),
        Amount::OpponentsYouAttackedThisCombat => state.combat.opponents_attacked_by(state, you),
        Amount::OpponentsYouAreAttacking => state.combat.opponents_being_attacked_by(state, you),
        Amount::DamageDealtToOpponentsThisTurn => damage_dealt_to_opponents_this_turn(state, you),
        Amount::SnowManaSpentToCast => snow_mana_spent_on(state, this, source_version),
        Amount::ManaColorSpentToCast(color) => {
            mana_color_spent_on(state, this, source_version, *color)
        }
        Amount::ColorsOfManaSpentToCast => colors_of_mana_spent_on(state, this, source_version),
        Amount::ConvokedCount => convoked_count_on(state, this, source_version),
        Amount::TokensCreatedThisTurn { filter, creator } => {
            super::players_for_source(*creator, state, you, Some(context.source))
                .map_or(0, |seats| {
                    tokens_created_this_turn_for_seats(state, you, context, filter, &seats)
                })
        }
        Amount::LeftZoneThisTurn {
            filter,
            from,
            owner_or_ctrl,
        } => super::players_for_source(*owner_or_ctrl, state, you, Some(context.source))
            .map_or(0, |seats| {
                left_zone_this_turn_for_seats(state, you, context, filter, *from, &seats)
            }),
        Amount::LifeLostThisTurn(who) => {
            turn_history_seats(*who, state, you, Some(context.source))
                .map_or(0, |seats| life_lost_for_seats(state, &seats))
        }
        Amount::HighestLifeLostThisTurn(who) => {
            turn_history_seats(*who, state, you, Some(context.source))
                .map_or(0, |seats| highest_life_lost_for_seats(state, &seats))
        }
        Amount::PlayersWhoLostLifeThisTurn(who) => {
            turn_history_seats(*who, state, you, Some(context.source))
                .map_or(0, |seats| seats_that_lost_life(state, &seats))
        }
        Amount::CardsDiscardedThisTurn(who) => {
            turn_history_seats(*who, state, you, Some(context.source))
                .map_or(0, |seats| cards_discarded_for_seats(state, &seats))
        }
        Amount::PermanentsSacrificedThisTurn { who, filter } => {
            turn_history_seats(*who, state, you, Some(context.source)).map_or(0, |seats| {
                permanents_sacrificed_for_seats(state, you, context, filter, &seats)
            })
        }
        Amount::EntrySacrifices => entry_sacrifices_on(state, this),
        Amount::SpellsWarpedThisTurn(who) => {
            super::players_for_source(*who, state, you, Some(context.source)).map_or(0, |seats| {
                u32::try_from(
                    state
                        .per_turn
                        .spells_warped
                        .iter()
                        .filter(|p| seats.contains(p))
                        .count(),
                )
                .unwrap_or(u32::MAX)
            })
        }
        Amount::ManaExpendedOnSpellsThisTurn(who) => {
            super::players_for_source(*who, state, you, Some(context.source)).map_or(0, |seats| {
                seats
                    .iter()
                    .fold(0u32, |acc, &p| acc.saturating_add(state.per_turn.mana_expended_by(p)))
            })
        }
        Amount::IfCondition {
            condition,
            then,
            otherwise,
        } => {
            let holds = if source_version.is_some() || event_amount.is_some() {
                super::condition_with_event_amount(
                    state,
                    you,
                    context,
                    **condition,
                    source_version,
                    None,
                    event_amount,
                )
            } else {
                super::condition_holds_with_context(state, you, context, **condition)
            };
            let branch = if holds { then } else { otherwise };
            eval_nested(branch)
        }
        Amount::GreatestPowerAmong(filter) => greatest_among(state, filter, GreatestMetric::Power, |object| {
            matches_with_context(filter, state, object, you, context)
        }),
        Amount::GreatestToughnessAmong(filter) => greatest_among(state, filter, GreatestMetric::Toughness, |object| {
            matches_with_context(filter, state, object, you, context)
        }),
        Amount::GreatestManaValueAmong(filter) => greatest_among(state, filter, GreatestMetric::ManaValue, |object| {
            matches_with_context(filter, state, object, you, context)
        }),
        Amount::TotalCountersAmong {
            filter,
            controller,
            kind,
            exclude_source,
        } => {
            let seats = controller.map(|who| {
                super::players_for_source(who, state, you, Some(this)).unwrap_or_default()
            });
            total_counters_among(state, *kind, |obj| {
                !(*exclude_source
                    && obj.id == this
                    && source_version.is_none_or(|version| version == obj.version))
                    && seats.as_ref().is_none_or(|seats| seats.contains(&obj.controller))
                    && matches_with_context(filter, state, obj, you, context)
            })
        }
        Amount::Devotion { who, colors } => {
            super::players_for_source(*who, state, you, Some(context.source))
                .map_or(0, |seats| devotion_for_players(state, &seats, *colors))
        }
        Amount::PartySize(who) => super::players_for_source(*who, state, you, Some(context.source))
            .map_or(0, |seats| {
                seats
                    .into_iter()
                    .map(|seat| crate::layers::counts::live_party_size(state, seat))
                    .max()
                    .unwrap_or(0)
            }),
        Amount::Domain(who) => super::players_for_source(*who, state, you, Some(context.source))
            .map_or(0, |seats| {
                seats
                    .into_iter()
                    .map(|seat| domain_for_player(state, seat))
                    .max()
                    .unwrap_or(0)
            }),
        Amount::TotalCountersOnSubject => state
            .damage_source(context.source, None)
            .or_else(|| state.object_or_departed(context.source))
            .map_or(0, |obj| {
                obj.counters
                    .iter()
                    .map(|(_, n)| u32::from(n))
                    .fold(0_u32, u32::saturating_add)
            }),
        Amount::PlayerCounters { player, kind } => {
            super::players_for_source(*player, state, you, Some(context.source)).map_or(0, |seats| {
                player_counter_total(state, &seats, *kind)
            })
        }
        Amount::RingTemptedCount(who) => {
            super::players_for_source(*who, state, you, Some(context.source)).map_or(0, |seats| {
                seats
                    .into_iter()
                    .map(|seat| {
                        state
                            .players
                            .get(usize::from(seat.get()))
                            .map_or(0, |p| u32::from(p.ring_temptations))
                    })
                    .max()
                    .unwrap_or(0)
            })
        }
        Amount::SpellsCastThisTurn(who) => {
            super::players_for_source(*who, state, you, Some(context.source)).map_or(0, |seats| {
                seats
                    .into_iter()
                    .fold(0_u32, |acc, p| acc.saturating_add(state.per_turn.spells_cast_by(p)))
            })
        }
        Amount::CardsDrawnThisTurn(who) => {
            super::players_for_source(*who, state, you, Some(context.source)).map_or(0, |seats| {
                seats.into_iter().fold(0_u32, |acc, p| {
                    acc.saturating_add(
                        state
                            .per_turn
                            .draws
                            .get(usize::from(p.get()))
                            .copied()
                            .unwrap_or(0),
                    )
                })
            })
        }
        Amount::TotalPowerAmong(filter) => {
            total_among(state, you, filter, context, |chars| chars.power)
        }
        Amount::TotalToughnessAmong(filter) => {
            total_among(state, you, filter, context, |chars| chars.toughness)
        }
        Amount::BeheldOrRevealedPower => beheld_or_revealed_power(state, this, source_version),
        Amount::BeheldOrRevealedManaValue => {
            beheld_or_revealed_mana_value(state, this, source_version)
        }
        Amount::DistinctPowersAmong(filter) => distinct_powers_among(state, you, filter, context),
        Amount::CommanderCasts(who) => {
            super::players_for_source(*who, state, you, Some(context.source)).map_or(0, |seats| {
                seats.into_iter().fold(0_u32, |acc, p| {
                    acc.saturating_add(
                        state
                            .commander_casts
                            .get(usize::from(p.get()))
                            .copied()
                            .unwrap_or(0),
                    )
                })
            })
        }
        Amount::HighestControlledCount { among, filter } => {
            super::players_for_source(*among, state, you, Some(context.source)).map_or(0, |seats| {
                seats
                    .into_iter()
                    .filter(|p| !state.players[usize::from(p.get())].has_lost())
                    .map(|p| count_controlled_by(state, p, you, filter, context))
                    .max()
                    .unwrap_or(0)
            })
        }
        Amount::HighestCardsDrawnThisTurn(who) => {
            turn_history_seats(*who, state, you, Some(context.source)).map_or(0, |seats| {
                seats
                    .iter()
                    .map(|&p| {
                        state
                            .per_turn
                            .draws
                            .get(usize::from(p.get()))
                            .copied()
                            .unwrap_or(0)
                    })
                    .max()
                    .unwrap_or(0)
            })
        }
        // One player's casts, not the group's (Mindbreak Trap's ruling); an
        // opponent who has since left still cast them (CR 800.4a).
        Amount::HighestSpellsCastThisTurn(who) => {
            turn_history_seats(*who, state, you, Some(context.source)).map_or(0, |seats| {
                seats
                    .iter()
                    .map(|&p| state.per_turn.spells_cast_by(p))
                    .max()
                    .unwrap_or(0)
            })
        }
        Amount::TotalManaValueInZone { zone, filter } => {
            total_mana_value_in_zone(filter, *zone, state, you, context)
        }
        Amount::DistinctExactManaCostsInZone { zone, filter } => {
            distinct_exact_mana_costs_in_zone(filter, *zone, state, you, context)
        }
        Amount::DistinctCardTypesInZone { zone, filter } => {
            distinct_card_types_in_zone(filter, *zone, state, you, context)
        }
        Amount::DistinctSacrificedCardTypesThisTurn(who) => {
            super::players_for_source(*who, state, you, Some(context.source))
                .map_or(0, |seats| distinct_sacrificed_card_types_for_seats(state, &seats))
        }
        Amount::OpponentsAttackedThisTurn => opponents_attacked_this_turn(state, you),
        Amount::YourSpeed => state
            .players
            .get(usize::from(you.get()))
            .map_or(0, |player| u32::from(player.speed)),
        Amount::OpponentsDealtCombatDamageThisTurn => u32::try_from(
            state.players.iter().filter(|p| state.is_opponent(p.id, you)
                && state.per_turn.damage_log.iter().any(|entry| entry.combat && entry.amount > 0 && entry.to == crate::event::DamageTarget::Player(p.id))).count()
        ).unwrap_or(u32::MAX),
        Amount::OpponentsDealtDamageThisTurn => u32::try_from(
            state
                .players
                .iter()
                .filter(|p| {
                    !state.has_left(p.id)
                        && state.is_opponent(p.id, you)
                        && state
                            .per_turn
                            .damage_dealt_to
                            .get(usize::from(p.id.get()))
                            .copied()
                            .unwrap_or(0)
                            > 0
                })
                .count(),
        )
        .unwrap_or(u32::MAX),
        Amount::NonCombatDamageDealtToOpponentsThisTurn => {
            noncombat_damage_dealt_to_opponents_this_turn(state, you)
        }
        Amount::EnergyRemovedThisTurn(who) => {
            super::players_for_source(*who, state, you, Some(context.source))
                .map_or(0, |seats| energy_removed_for_seats(state, &seats))
        }
        Amount::TimesDoneThisTurn(who, deeds) => {
            super::players_for_source(*who, state, you, Some(context.source))
                .map_or(0, |seats| state.times_done(&seats, deeds))
        }
        Amount::AttachedPower => state
            .object(this)
            .filter(|o| o.zone == crate::zone::Zone::Battlefield)
            .and_then(|o| o.attached_to)
            .and_then(|host| state.object(host))
            .filter(|host| host.zone == crate::zone::Zone::Battlefield)
            .and_then(|host| host.characteristics().power)
            .map_or(0, |p| u32::try_from(p.max(0)).unwrap_or(0)),
        Amount::TreasureManaSpent => treasure_mana_spent_on(state, this, source_version),
    }
}

pub(crate) fn total_counters_among(
    state: &GameState,
    kind: Option<CounterKind>,
    mut matches: impl FnMut(&crate::object::GameObject) -> bool,
) -> u32 {
    state
        .battlefield_seen()
        .filter_map(|id| state.object(id))
        .filter(|obj| matches(obj))
        .map(|obj| obj.counters.count(kind))
        .fold(0, u32::saturating_add)
}

#[derive(Clone, Copy)]
pub(crate) enum GreatestMetric {
    Power,
    Toughness,
    ManaValue,
}

/// The greatest value as an effect's result, never below 0 (CR 107.1b), and
/// 0 when nothing matches.
pub(crate) fn greatest_among(
    state: &GameState,
    filter: &Filter,
    metric: GreatestMetric,
    matches: impl Fn(&crate::object::GameObject) -> bool,
) -> u32 {
    greatest_value(state, filter, metric, matches)
        .map_or(0, |greatest| u32::try_from(greatest.max(0)).unwrap_or(0))
}

/// The greatest power or toughness `amount` asks for as a comparison reads
/// it, magnitude and sign: a comparison uses a negative number as it is (CR
/// 107.1b), so a lone -1/3 has the greatest power (Topple, Might Makes
/// Right). `None` for every other amount, whose sign is its own.
pub(crate) fn signed_greatest(
    state: &GameState,
    amount: &Amount,
    matches: impl Fn(&Filter, &crate::object::GameObject) -> bool,
) -> Option<(u32, bool)> {
    let (filter, metric) = match amount {
        Amount::GreatestPowerAmong(filter) => (filter, GreatestMetric::Power),
        Amount::GreatestToughnessAmong(filter) => (filter, GreatestMetric::Toughness),
        _ => return None,
    };
    // COMPAT(rules_revision 6): below it the greatest was never less than 0
    // in a comparison either, so no creature of negative power had it.
    if state.rules_revision < 6 {
        return None;
    }
    let greatest =
        greatest_value(state, filter, metric, |object| matches(filter, object)).unwrap_or(0);
    let magnitude = u32::try_from(greatest.unsigned_abs()).unwrap_or(u32::MAX);
    Some((magnitude, greatest < 0))
}

fn greatest_value(
    state: &GameState,
    filter: &Filter,
    metric: GreatestMetric,
    matches: impl Fn(&crate::object::GameObject) -> bool,
) -> Option<i64> {
    let value = |obj: &crate::object::GameObject| -> Option<i64> {
        let chars = obj.characteristics();
        match metric {
            GreatestMetric::Power => chars.power.map(i64::from),
            GreatestMetric::Toughness => chars.toughness.map(i64::from),
            GreatestMetric::ManaValue => Some(i64::from(chars.mana_value())),
        }
    };
    if crate::state::filter_reaches_other_zones(filter) {
        state
            .arena
            .iter()
            .filter(|(_, o)| {
                o.zone != crate::zone::Zone::OutsideGame
                    && !(o.zone == crate::zone::Zone::Battlefield
                        && o.status.contains(crate::object::Status::PHASED_OUT))
                    && matches(o)
            })
            .filter_map(|(_, o)| value(o))
            .max()
    } else {
        state
            .battlefield_seen()
            .filter_map(|id| state.object(id))
            .filter(|o| matches(o))
            .filter_map(value)
            .max()
    }
}

/// Devotion to `colors` across `seats` (`CR 700.5`): counts each mana symbol
/// whose colors intersect `colors` once per symbol among permanents controlled
/// by those players on the battlefield, excluding nonmodal DFC / disturb / meld
/// back faces which have no mana cost (`CR 712.8e`).
pub(crate) fn devotion_for_players(
    state: &GameState,
    seats: &[PlayerId],
    colors: baylee_core::color::ColorSet,
) -> u32 {
    if colors.is_empty() || seats.is_empty() {
        return 0;
    }
    let mut total = 0_u32;
    for id in state.battlefield_seen() {
        let Some(object) = state.object(id) else {
            continue;
        };
        if !seats.contains(&object.controller) {
            continue;
        }
        total = total.saturating_add(mana_symbols_of(object, colors));
    }
    total
}

/// The mana symbols of any of `colors` in an object's mana cost (CR 107.4),
/// each once, a hybrid symbol of two of them too. A face that only borrows its
/// mana value from the front has no mana cost (CR 202.3b).
#[must_use]
pub fn mana_symbols_of(
    object: &crate::object::GameObject,
    colors: baylee_core::color::ColorSet,
) -> u32 {
    let chars = object.characteristics();
    if chars.front_mana_value.is_some() {
        return 0;
    }
    chars.mana_cost.symbols_of(colors)
}

/// The sum of a number the permanents that match have; one below nought
/// counts against the others, and the whole is never below it (CR 107.1b).
fn total_among(
    state: &GameState,
    you: PlayerId,
    filter: &Filter,
    context: RuleContext,
    number: impl Fn(&crate::object::Characteristics) -> Option<i16>,
) -> u32 {
    let mut sum: i64 = 0;
    for id in state.battlefield_seen() {
        let Some(obj) = state.object(id) else {
            continue;
        };
        if matches_with_context(filter, state, obj, you, context)
            && let Some(number) = number(obj.characteristics())
        {
            sum = sum.saturating_add(i64::from(number));
        }
    }
    u32::try_from(sum.max(0)).unwrap_or(u32::MAX)
}

fn greatest_commander_mana_value(state: &GameState, you: PlayerId) -> u32 {
    state
        .commanders
        .get(you.get() as usize)
        .into_iter()
        .flatten()
        .filter_map(|commander| state.object(commander.object))
        .map(|object| object.characteristics().mana_value())
        .max()
        .unwrap_or(0)
}

pub(crate) fn distinct_card_types_in_zone(
    filter: &Filter,
    zone: ZoneSel,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> u32 {
    let require_card = !matches!(zone, ZoneSel::Battlefield);
    let mut seen = baylee_core::types::TypeSet::EMPTY;
    visit_zone(zone, state, you, context, |id| {
        if let Some(obj) = state.object(id)
            && (!require_card || obj.is_card())
            && matches_with_context(filter, state, obj, you, context)
        {
            seen = seen.union(obj.characteristics().types);
        }
    });
    seen.intersection(crate::resolve::remembered::PAPER_CARD_TYPES)
        .bits()
        .count_ones()
}

pub(crate) fn distinct_sacrificed_card_types_for_seats(
    state: &GameState,
    seats: &[PlayerId],
) -> u32 {
    let mut seen = baylee_core::types::TypeSet::EMPTY;
    for rec in &state.per_turn.sacrificed_permanents.items {
        if seats.contains(&rec.controller) {
            seen = seen.union(rec.snapshot.characteristics().types);
        }
    }
    seen.intersection(crate::resolve::remembered::PAPER_CARD_TYPES)
        .bits()
        .count_ones()
}

pub(crate) fn energy_removed_for_seats(state: &GameState, seats: &[PlayerId]) -> u32 {
    state
        .per_turn
        .energy_removed
        .items
        .iter()
        .filter(|rec| seats.contains(&rec.player))
        .fold(0_u32, |acc, rec| acc.saturating_add(rec.amount))
}

fn opponents_attacked_this_turn(state: &GameState, you: PlayerId) -> u32 {
    let mut defenders = baylee_core::ids::SeatSet::new();
    for rec in &state.per_turn.opponents_attacked.items {
        if rec.attacker == you && state.is_opponent(rec.defender, you) {
            defenders.insert(rec.defender);
        }
    }
    u32::try_from(defenders.len()).unwrap_or(u32::MAX)
}

fn noncombat_damage_dealt_to_opponents_this_turn(state: &GameState, you: PlayerId) -> u32 {
    state
        .per_turn
        .damage_log
        .iter()
        .filter(|entry| {
            !entry.combat
                && matches!(
                    entry.to,
                    crate::event::DamageTarget::Player(p) if state.is_opponent(p, you)
                )
        })
        .fold(0_u32, |acc, entry| acc.saturating_add(entry.amount))
}

fn opponents_life_lost(state: &GameState, you: PlayerId) -> u32 {
    // Earlier life loss still counts if that opponent has since left the game.
    state
        .players
        .iter()
        .filter(|p| state.is_opponent(p.id, you))
        .fold(0u32, |total, p| {
            total.saturating_add(state.per_turn.life_lost_amount[usize::from(p.id.get())])
        })
}

pub(crate) fn damage_dealt_to_opponents_this_turn(state: &GameState, you: PlayerId) -> u32 {
    state
        .players
        .iter()
        .filter(|p| !state.has_left(p.id) && state.is_opponent(p.id, you))
        .fold(0u32, |total, p| {
            total.saturating_add(state.per_turn.damage_dealt_to[usize::from(p.id.get())])
        })
}

fn distinct_colors(state: &GameState, you: PlayerId, filter: &Filter, context: RuleContext) -> u32 {
    u32::from(colors_among(state, you, filter, context).len())
}

/// Distinct represented colors, with duplicates collapsed in a five-bit set.
pub(crate) fn colors_among(
    state: &GameState,
    you: PlayerId,
    filter: &Filter,
    context: RuleContext,
) -> baylee_core::color::ColorSet {
    let mut colors = baylee_core::color::ColorSet::EMPTY;
    for id in state.battlefield_seen() {
        if let Some(obj) = state.object(id)
            && matches_with_context(filter, state, obj, you, context)
        {
            colors = colors.union(obj.characteristics().colors);
        }
    }
    colors
}

fn basic_land_types(
    state: &GameState,
    you: PlayerId,
    filter: &Filter,
    context: RuleContext,
) -> u32 {
    let mut seen = baylee_core::types::SubtypeSet::EMPTY;
    for id in state.battlefield_seen() {
        if let Some(obj) = state.object(id)
            && matches_with_context(filter, state, obj, you, context)
        {
            seen.union_with(obj.characteristics().subtypes);
        }
    }
    // Domain counts distinct types, not lands: union before intersecting
    // with CR 305.6's shared set of basic land types.
    baylee_core::types::SubtypeSet::BASIC_LANDS
        .iter()
        .filter(|t| seen.contains(*t))
        .count() as u32
}

/// The different subtypes of one kind `objects` have between them (CR 205.3).
/// A changeling's characteristics name every creature type, and another kind's
/// subtypes on the same object are not counted.
pub(crate) fn subtypes_of_kind<'a>(
    kind: baylee_cards_dsl::SubtypeKind,
    objects: impl Iterator<Item = &'a crate::object::GameObject>,
) -> u32 {
    use baylee_cards_dsl::SubtypeKind;
    use baylee_core::generated::subtypes::{ALL_CREATURE_TYPES, ALL_PLANESWALKER_TYPES};
    let mut seen = baylee_core::types::SubtypeSet::EMPTY;
    for object in objects {
        seen.union_with(object.characteristics().subtypes);
    }
    let of_kind = match kind {
        SubtypeKind::Creature => ALL_CREATURE_TYPES,
        SubtypeKind::Planeswalker => ALL_PLANESWALKER_TYPES,
    };
    u32::try_from(of_kind.iter().filter(|t| seen.contains(*t)).count()).unwrap_or(u32::MAX)
}

/// The version of `source` an ability means that is on the stack after its
/// source has left: what that one exiled (CR 113.7a, 608.2h). `None` while the
/// source is where it was.
pub(crate) fn exiling_version(state: &GameState, source: ObjectId) -> Option<u32> {
    // COMPAT(rules_revision 6): below it the cards were no longer found.
    if state.rules_revision < 6 {
        return None;
    }
    let object = state.object(source)?;
    if matches!(object.zone, Zone::Battlefield | Zone::Stack) {
        return None;
    }
    let version = object.version.checked_sub(1)?;
    state
        .damage_source(source, Some(version))
        .is_some_and(|before| before.zone == Zone::Battlefield)
        .then_some(version)
}

/// Cards in exile linked to `context.source` (at `source_version` if given,
/// or its current version otherwise) that match `filter`.
pub(crate) fn linked_exile_cards(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    source_version: Option<u32>,
    filter: &Filter,
) -> Vec<ObjectId> {
    let source = context.source;
    let source_ref = source_version
        .map(|version| baylee_core::ids::DamageSourceRef {
            object: source,
            version,
        })
        .or_else(|| state.source_identity(source));
    let mut out = Vec::new();
    for player in &state.players {
        for &id in state.zones.list(ZoneLocation::Exile(player.id)) {
            if let Some(obj) = state.object(id)
                && obj.is_card()
                && (obj.riders.iter().any(|r| match *r {
                    crate::object::Rider::Linked { host, .. } => {
                        host == source
                            && source_ref.is_none_or(|s| {
                                state
                                    .source_memory
                                    .linked
                                    .get(&baylee_core::ids::DamageSourceRef {
                                        object: obj.id,
                                        version: obj.version,
                                    })
                                    .is_none_or(|&linked| linked == s)
                            })
                    }
                    crate::object::Rider::ExiledWith { host, version } => {
                        host == source
                            && source_ref.is_none_or(|s| {
                                version == u16::try_from(s.version).unwrap_or(u16::MAX)
                            })
                    }
                    _ => false,
                }) || state
                    .damage_source(source, source_version)
                    .is_some_and(|src_obj| {
                        src_obj
                            .riders
                            .contains(&crate::object::Rider::SpellCostExile(
                                baylee_core::ids::DamageSourceRef {
                                    object: obj.id,
                                    version: obj.version,
                                },
                            ))
                    }))
                && matches_with_context(filter, state, obj, you, context)
            {
                out.push(id);
            }
        }
    }
    out
}

/// Face-up cards in exile linked to `source`'s current incarnation, in seat and
/// exile order. Face-down exiled cards (`Status::FACE_DOWN`, CR 406.3) are
/// never returned, because their characteristics are hidden from the public
/// table.
#[must_use]
pub fn public_linked_exile_cards(state: &GameState, source: ObjectId) -> Vec<ObjectId> {
    if !state
        .players
        .iter()
        .any(|p| !state.zones.list(ZoneLocation::Exile(p.id)).is_empty())
    {
        return Vec::new();
    }
    let Some(src_obj) = state.object(source) else {
        return Vec::new();
    };
    let source_ref = baylee_core::ids::DamageSourceRef {
        object: source,
        version: src_obj.version,
    };
    let acquisition = src_obj.rules_acquisition();
    let mut out = Vec::new();
    for player in &state.players {
        for &id in state.zones.list(ZoneLocation::Exile(player.id)) {
            if let Some(obj) = state.object(id)
                && obj.is_card()
                && !obj.status.contains(crate::object::Status::FACE_DOWN)
                && (obj.riders.iter().any(|r| match *r {
                    crate::object::Rider::Linked { host, .. } => {
                        host == source
                            && state
                                .source_memory
                                .linked
                                .get(&baylee_core::ids::DamageSourceRef {
                                    object: obj.id,
                                    version: obj.version,
                                })
                                .is_none_or(|&linked| linked == source_ref)
                    }
                    crate::object::Rider::Haunting(creature) => creature == source_ref,
                    crate::object::Rider::ExiledWith { host, version } => {
                        host == source
                            && version == u16::try_from(source_ref.version).unwrap_or(u16::MAX)
                    }
                    crate::object::Rider::LinkedExile {
                        source: linked_source,
                        acquisition: linked_acquisition,
                    } => linked_source == source_ref && linked_acquisition == acquisition,
                    _ => false,
                }) || src_obj
                    .riders
                    .contains(&crate::object::Rider::SpellCostExile(
                        baylee_core::ids::DamageSourceRef {
                            object: obj.id,
                            version: obj.version,
                        },
                    )))
            {
                out.push(id);
            }
        }
    }
    out
}

/// Visits visible objects in a selected zone without copying its index.
fn visit_zone(
    zone: ZoneSel,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    mut visit: impl FnMut(ObjectId),
) {
    if state.limits_range() {
        visit_zone_objects(zone, state, you, context, |id| {
            if state.object_in_range(you, id) {
                visit(id);
            }
        });
    } else {
        visit_zone_objects(zone, state, you, context, visit);
    }
}

fn visit_zone_objects(
    zone: ZoneSel,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    mut visit: impl FnMut(ObjectId),
) {
    let location = match zone {
        ZoneSel::Battlefield => {
            state.battlefield_seen().for_each(visit);
            return;
        }
        ZoneSel::GraveyardOpponents => {
            for player in &state.players {
                if !player.has_lost() && state.is_opponent(player.id, you) {
                    for &id in state.zones.list(ZoneLocation::Graveyard(player.id)) {
                        visit(id);
                    }
                }
            }
            return;
        }
        ZoneSel::GraveyardOf(who) => {
            for player in
                super::players_for_source(who, state, you, Some(context.source)).unwrap_or_default()
            {
                for &id in state.zones.list(ZoneLocation::Graveyard(player)) {
                    visit(id);
                }
            }
            return;
        }
        ZoneSel::GraveyardAll => {
            for player in &state.players {
                for &id in state.zones.list(ZoneLocation::Graveyard(player.id)) {
                    visit(id);
                }
            }
            return;
        }
        ZoneSel::LinkedExile => {
            for id in linked_exile_cards(state, you, context, None, &Filter::Any) {
                visit(id);
            }
            return;
        }
        ZoneSel::LinkedPermanents => {
            let source = state.source_identity(context.source);
            for id in state.battlefield_seen() {
                let link = source.map(crate::object::Rider::LinkedPermanent);
                if link
                    .is_some_and(|link| state.object(id).is_some_and(|o| o.riders.contains(&link)))
                {
                    visit(id);
                }
            }
            return;
        }
        ZoneSel::ExileAll => {
            for player in &state.players {
                for &id in state.zones.list(ZoneLocation::Exile(player.id)) {
                    visit(id);
                }
            }
            return;
        }
        ZoneSel::HandOf(who) => {
            for player in
                super::players_for_source(who, state, you, Some(context.source)).unwrap_or_default()
            {
                for &id in state.zones.list(ZoneLocation::Hand(player)) {
                    visit(id);
                }
            }
            return;
        }
        ZoneSel::LibraryOf(who) => {
            for player in
                super::players_for_source(who, state, you, Some(context.source)).unwrap_or_default()
            {
                for &id in state.zones.list(ZoneLocation::Library(player)) {
                    visit(id);
                }
            }
            return;
        }
        ZoneSel::LibraryYou => ZoneLocation::Library(you),
        ZoneSel::GraveyardYou => ZoneLocation::Graveyard(you),
        ZoneSel::HandActivePlayer => ZoneLocation::Hand(state.active_subject()),
        ZoneSel::HandYou => ZoneLocation::Hand(you),
        ZoneSel::HandChosen => {
            if let Some(chosen) = state.object(context.source).and_then(|o| o.chosen_player) {
                ZoneLocation::Hand(chosen)
            } else {
                return;
            }
        }
    };
    for &id in state.zones.list(location) {
        visit(id);
    }
}

/// Colors of matching objects in the selected zone; colorless contributes none.
pub(crate) fn colors_in_zone(
    filter: &Filter,
    zone: ZoneSel,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> baylee_core::color::ColorSet {
    let mut colors = baylee_core::color::ColorSet::EMPTY;
    visit_zone(zone, state, you, context, |id| {
        if let Some(object) = state.object(id)
            && matches_with_context(filter, state, object, you, context)
        {
            colors = colors.union(object.characteristics().colors);
        }
    });
    colors
}

/// Counts matching objects in the selected zone from this ability's perspective.
fn count_in_zone(
    filter: &Filter,
    zone: ZoneSel,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> u32 {
    let mut count = 0u32;
    visit_zone(zone, state, you, context, |id| {
        if state
            .object(id)
            .is_some_and(|object| matches_with_context(filter, state, object, you, context))
        {
            count = count.saturating_add(1);
        }
    });
    count
}

pub(crate) fn count_controlled_by(
    state: &GameState,
    controller: PlayerId,
    you: PlayerId,
    filter: &Filter,
    context: RuleContext,
) -> u32 {
    if !state.in_range(you, controller) {
        return 0;
    }
    u32::try_from(
        state
            .battlefield_view()
            .iter()
            .filter(|id| {
                state.object(**id).is_some_and(|object| {
                    object.controller == controller
                        && matches_with_context(filter, state, object, you, context)
                })
            })
            .count(),
    )
    .unwrap_or(u32::MAX)
}

fn source_object_for_version(
    state: &GameState,
    this: ObjectId,
    source_version: Option<u32>,
) -> Option<&crate::object::GameObject> {
    match source_version {
        Some(v) => state.damage_source(this, Some(v)),
        None => state.object(this),
    }
}

/// Number of distinct basic land types among lands `seat` controls (CR 305.6).
#[must_use]
pub(crate) fn domain_for_player(state: &GameState, seat: PlayerId) -> u32 {
    use baylee_core::generated::subtypes::land;
    use baylee_core::types::TypeSet;
    const BASICS: [baylee_core::ids::SubtypeId; 5] = [
        land::PLAINS,
        land::ISLAND,
        land::SWAMP,
        land::MOUNTAIN,
        land::FOREST,
    ];
    let mut seen = [false; 5];
    for id in state.battlefield_seen() {
        let Some(obj) = state.object(id) else {
            continue;
        };
        if obj.controller != seat {
            continue;
        }
        let c = obj.characteristics();
        if !c.types.contains(TypeSet::LAND) {
            continue;
        }
        for (slot, basic) in seen.iter_mut().zip(BASICS) {
            if c.subtypes.contains(basic) {
                *slot = true;
            }
        }
    }
    seen.into_iter().filter(|&b| b).count() as u32
}

/// CR 810.10a: "poison counters your opponents have" counts each team's
/// counters just once. A query naming only one head still sees all of them.
pub(crate) fn player_counter_total(
    state: &GameState,
    seats: &[PlayerId],
    kind: baylee_cards_dsl::CounterKind,
) -> u32 {
    let shared = kind == baylee_cards_dsl::CounterKind::Poison && state.two_headed_giant();
    let mut total = 0_u32;
    for (i, &seat) in seats.iter().enumerate() {
        if shared
            && state
                .other_head(seat)
                .is_some_and(|other| seats[..i].contains(&other))
        {
            continue;
        }
        total = total.saturating_add(player_counter_count(state, seat, kind));
    }
    total
}

/// Number of `kind` counters currently on `seat`.
#[must_use]
pub(crate) fn player_counter_count(
    state: &GameState,
    seat: PlayerId,
    kind: baylee_cards_dsl::CounterKind,
) -> u32 {
    state
        .players
        .get(usize::from(seat.get()))
        .map_or(0, |player| u32::from(player.counters_of(kind)))
}

/// Greatest number of cards in hand among active opponents of `you` (`0` if none).
pub(crate) fn highest_opponent_hand_size(state: &GameState, you: PlayerId) -> u32 {
    state
        .players
        .iter()
        .filter(|p| !state.has_left(p.id) && state.is_opponent(p.id, you))
        .map(|p| {
            u32::try_from(state.zones.list(ZoneLocation::Hand(p.id)).len()).unwrap_or(u32::MAX)
        })
        .max()
        .unwrap_or(0)
}

/// Count of frozen per-turn zone changes matching `filter`, `from`, `to`, and `seats`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn entered_this_turn_for_seats(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    filter: &Filter,
    from: Option<baylee_cards_dsl::ZoneRef>,
    to: baylee_cards_dsl::ZoneRef,
    seats: &[PlayerId],
    exclude_source: bool,
    source_version: Option<u32>,
) -> u32 {
    if seats.is_empty() {
        return 0;
    }
    let excluded = exclude_source
        .then(|| {
            source_version
                .map(|version| baylee_core::ids::DamageSourceRef {
                    object: context.source,
                    version,
                })
                .or_else(|| state.source_identity(context.source))
        })
        .flatten();
    let mut count = 0_u32;
    for record in &state.per_turn.zone_changes.items {
        if !record.to.matches_ref(to) {
            continue;
        }
        if let Some(expected_from) = from
            && !record.from.is_some_and(|rf| rf.matches_ref(expected_from))
        {
            continue;
        }
        if excluded.is_some_and(|ex| record.object == ex) {
            continue;
        }
        let Some(obj) = record.snapshot.as_deref().or_else(|| {
            state
                .object(record.object.object)
                .filter(|o| o.version == record.object.version)
        }) else {
            continue;
        };
        let seat = if record.to.is_shared() {
            if record.snapshot.is_none() {
                obj.controller
            } else {
                record.controller
            }
        } else {
            record.owner
        };
        if !seats.contains(&seat) {
            continue;
        }
        if matches_with_context(filter, state, obj, you, context) {
            count = count.saturating_add(1);
        }
    }
    count
}

/// Spells cast this turn by any player in `seats` matching `filter` as cast.
pub(crate) fn spells_cast_matching_for_seats(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    filter: &Filter,
    seats: &[PlayerId],
) -> u32 {
    if seats.is_empty() {
        return 0;
    }
    let mut count = 0_u32;
    for record in &state.per_turn.spells_cast_log.items {
        if seats.contains(&record.caster)
            && matches_with_context(filter, state, &record.snapshot, you, context)
        {
            count = count.saturating_add(1);
        }
    }
    count
}

/// The spells of [`spells_cast_matching_for_seats`] without the source: the
/// spell itself while it is on the stack, or the spell this permanent was
/// (the incarnation before it). A card cast twice this turn was two spells
/// (CR 400.7), and only the last of them is the source.
pub(crate) fn other_spells_cast_for_seats(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    source_version: Option<u32>,
    filter: &Filter,
    seats: &[PlayerId],
) -> u32 {
    let version = source_version.or_else(|| {
        state
            .source_identity(context.source)
            .map(|source| source.version)
    });
    let is_source = |spell: baylee_core::ids::DamageSourceRef| {
        spell.object == context.source
            && version.is_some_and(|version| {
                spell.version == version || spell.version.wrapping_add(1) == version
            })
    };
    let others = state
        .per_turn
        .spells_cast_log
        .items
        .iter()
        .filter(|record| {
            seats.contains(&record.caster)
                && !is_source(record.spell)
                && matches_with_context(filter, state, &record.snapshot, you, context)
        })
        .count();
    u32::try_from(others).unwrap_or(u32::MAX)
}

/// Distinct CR 205.2a card types among spells cast this turn by players in `seats`.
pub(crate) fn distinct_card_types_cast_for_seats(state: &GameState, seats: &[PlayerId]) -> u32 {
    use baylee_core::types::TypeSet;
    if seats.is_empty() {
        return 0;
    }
    let mut types = TypeSet::EMPTY;
    for record in &state.per_turn.spells_cast_log.items {
        if seats.contains(&record.caster) {
            types = types.union(record.snapshot.characteristics().types);
        }
    }
    // CR 205.2a / CR 205.3g: Attraction is an artifact subtype, not a card type.
    types.difference(TypeSet::ATTRACTION).bits().count_ones()
}

/// Distinct creature incarnations declared as attackers this turn by players in
/// `seats` that match `filter` (live if still present, or LKI if departed).
pub(crate) fn creatures_attacked_for_seats(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    filter: &Filter,
    seats: &[PlayerId],
) -> u32 {
    if seats.is_empty() {
        return 0;
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut count = 0_u32;
    for &(id, version, attacking_player) in &state.per_turn.attacked {
        if !seats.contains(&attacking_player) || !seen.insert((id, version)) {
            continue;
        }
        let Some(obj) = state.damage_source(id, Some(version)) else {
            continue;
        };
        if matches_with_context(filter, state, obj, you, context) {
            count = count.saturating_add(1);
        }
    }
    count
}

/// Number of distinct mana values (CR 202.3) among matching objects in `zone`.
fn distinct_mana_values_in_zone(
    filter: &Filter,
    zone: ZoneSel,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> u32 {
    let require_card = !matches!(zone, ZoneSel::Battlefield);
    let mut values = std::collections::BTreeSet::<u32>::new();
    visit_zone(zone, state, you, context, |id| {
        if let Some(object) = state.object(id)
            && (!require_card || object.is_card())
            && matches_with_context(filter, state, object, you, context)
        {
            values.insert(object.characteristics().mana_value());
        }
    });
    u32::try_from(values.len()).unwrap_or(u32::MAX)
}

/// Number of distinct nonempty names (`CR 201.2a`) among matching objects in `zone`.
fn distinct_names_in_zone(
    filter: &Filter,
    zone: ZoneSel,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> u32 {
    let require_card = !matches!(zone, ZoneSel::Battlefield);
    let mut names = std::collections::BTreeSet::<baylee_core::ids::NameRef>::new();
    visit_zone(zone, state, you, context, |id| {
        if let Some(object) = state.object(id)
            && (!require_card || object.is_card())
            && matches_with_context(filter, state, object, you, context)
        {
            let name = object.characteristics().name;
            if name != crate::state::NAMELESS {
                names.insert(name);
            }
        }
    });
    u32::try_from(names.len()).unwrap_or(u32::MAX)
}

/// Number of distinct projected powers (`CR 208.3`) among matching battlefield permanents.
pub(crate) fn distinct_powers_among(
    state: &GameState,
    you: PlayerId,
    filter: &Filter,
    context: RuleContext,
) -> u32 {
    let mut powers = std::collections::BTreeSet::<i32>::new();
    for id in state.battlefield_seen() {
        if let Some(object) = state.object(id)
            && matches_with_context(filter, state, object, you, context)
            && let Some(power) = object.characteristics().power
        {
            powers.insert(i32::from(power));
        }
    }
    u32::try_from(powers.len()).unwrap_or(u32::MAX)
}

/// Sum of mana values (`CR 202.3`) of matching objects in `zone`.
fn total_mana_value_in_zone(
    filter: &Filter,
    zone: ZoneSel,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> u32 {
    let require_card = !matches!(zone, ZoneSel::Battlefield);
    let mut sum = 0_u32;
    visit_zone(zone, state, you, context, |id| {
        if let Some(object) = state.object(id)
            && (!require_card || object.is_card())
            && matches_with_context(filter, state, object, you, context)
        {
            sum = sum.saturating_add(object.characteristics().mana_value());
        }
    });
    sum
}

/// Number of distinct printed mana costs (`CR 202.1`; cards without a mana cost
/// have no mana cost to count) among matching cards in `zone`.
fn distinct_exact_mana_costs_in_zone(
    filter: &Filter,
    zone: ZoneSel,
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
) -> u32 {
    let require_card = !matches!(zone, ZoneSel::Battlefield);
    let mut seen: Vec<baylee_core::mana::ManaCost> = Vec::new();
    visit_zone(zone, state, you, context, |id| {
        if let Some(object) = state.object(id)
            && (!require_card || object.is_card())
            && matches_with_context(filter, state, object, you, context)
        {
            let cost = object.characteristics().mana_cost;
            if crate::casting::has_a_printed_cost(&cost) && !seen.contains(&cost) {
                seen.push(cost);
            }
        }
    });
    u32::try_from(seen.len()).unwrap_or(u32::MAX)
}

/// Seats matching `who` for cumulative per-turn history tallies (`CR 800.4a`:
/// earlier life loss, discards, or sacrifices by an opponent who subsequently
/// lost the game still happened this turn, matching [`opponents_life_lost`]).
pub(crate) fn turn_history_seats(
    who: baylee_cards_dsl::PlayerRel,
    state: &GameState,
    you: PlayerId,
    source: Option<ObjectId>,
) -> Option<smallvec::SmallVec<[PlayerId; 4]>> {
    use baylee_cards_dsl::PlayerRel;
    match who {
        PlayerRel::EachOpponent => Some(
            state
                .players
                .iter()
                .filter(|p| state.is_opponent(p.id, you))
                .map(|p| p.id)
                .collect(),
        ),
        PlayerRel::EachPlayer => Some(state.players.iter().map(|p| p.id).collect()),
        PlayerRel::EachOtherPlayer => Some(
            state
                .players
                .iter()
                .filter(|p| p.id != you)
                .map(|p| p.id)
                .collect(),
        ),
        _ => super::players_for_source(who, state, you, source).map(smallvec::SmallVec::from_vec),
    }
}

/// Count of tokens created this turn (`CR 111.1`, `CR 111.2`; `from == None` on
/// arrival to `Battlefield`, excluding resolving copies of permanent spells per
/// `CR 111.13`) by players in `seats` matching `filter`. A token that copies a
/// card is a created token like any other (`CR 707.2`).
pub(crate) fn tokens_created_this_turn_for_seats(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    filter: &Filter,
    seats: &[PlayerId],
) -> u32 {
    if seats.is_empty() {
        return 0;
    }
    let mut count = 0_u32;
    for record in &state.per_turn.zone_changes.items {
        if record.from.is_some()
            || record.to != crate::zone::Zone::Battlefield
            || !seats.contains(&record.owner)
        {
            continue;
        }
        let Some(obj) = record.snapshot.as_deref().or_else(|| {
            state
                .object(record.object.object)
                .filter(|o| o.version == record.object.version)
        }) else {
            continue;
        };
        // COMPAT(rules_revision 10): a token that copies a card was not counted,
        // because only one of a token definition says which token it is.
        let created = obj.token.is_some() || (state.rules_revision >= 10 && !obj.is_card());
        if created && matches_with_context(filter, state, obj, you, context) {
            count = count.saturating_add(1);
        }
    }
    count
}

/// Count of objects that left public zone `from` this turn (`CR 603.6c`,
/// `CR 603.10a`), matched against `filter` as each last existed in `from`.
pub(crate) fn left_zone_this_turn_for_seats(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    filter: &Filter,
    from: baylee_cards_dsl::ZoneRef,
    seats: &[PlayerId],
) -> u32 {
    if seats.is_empty() {
        return 0;
    }
    let mut count = 0_u32;
    for record in &state.per_turn.zone_changes.items {
        let Some(from_zone) = record.from.filter(|fz| fz.matches_ref(from)) else {
            continue;
        };
        // For arrivals onto `Battlefield` (`note_entry_history`), `record.snapshot`
        // describes the post-arrival permanent; the pre-departure incarnation in
        // `from_zone` was saved at `version - 1` in `damage_sources`.
        let departing = if record.to == crate::zone::Zone::Battlefield {
            record
                .object
                .version
                .checked_sub(1)
                .and_then(|prev_v| state.damage_source(record.object.object, Some(prev_v)))
                .filter(|prev| prev.zone == from_zone)
        } else {
            record.snapshot.as_deref()
        };
        let Some(obj) = departing else {
            continue;
        };
        let seat = if from_zone.is_shared() {
            if record.to == crate::zone::Zone::Battlefield {
                obj.controller
            } else {
                record.controller
            }
        } else {
            record.owner
        };
        if !seats.contains(&seat) {
            continue;
        }
        if matches_with_context(filter, state, obj, you, context) {
            count = count.saturating_add(1);
        }
    }
    count
}

/// Total life lost this turn summed across `seats`.
pub(crate) fn life_lost_for_seats(state: &GameState, seats: &[PlayerId]) -> u32 {
    seats.iter().fold(0_u32, |acc, &seat| {
        acc.saturating_add(
            state
                .per_turn
                .life_lost_amount
                .get(usize::from(seat.get()))
                .copied()
                .unwrap_or(0),
        )
    })
}

/// Greatest life lost this turn by any single seat in `seats`.
pub(crate) fn highest_life_lost_for_seats(state: &GameState, seats: &[PlayerId]) -> u32 {
    seats
        .iter()
        .map(|&seat| {
            state
                .per_turn
                .life_lost_amount
                .get(usize::from(seat.get()))
                .copied()
                .unwrap_or(0)
        })
        .max()
        .unwrap_or(0)
}

/// How many of `seats` lost any life this turn.
pub(crate) fn seats_that_lost_life(state: &GameState, seats: &[PlayerId]) -> u32 {
    let lost = seats
        .iter()
        .filter(|&&seat| highest_life_lost_for_seats(state, &[seat]) > 0);
    u32::try_from(lost.count()).unwrap_or(u32::MAX)
}

/// Total cards discarded this turn summed across `seats`.
pub(crate) fn cards_discarded_for_seats(state: &GameState, seats: &[PlayerId]) -> u32 {
    seats.iter().fold(0_u32, |acc, &seat| {
        acc.saturating_add(state.per_turn.cards_discarded_by(seat))
    })
}

/// Count of permanents sacrificed this turn by players in `seats` matching `filter`.
pub(crate) fn permanents_sacrificed_for_seats(
    state: &GameState,
    you: PlayerId,
    context: RuleContext,
    filter: &Filter,
    seats: &[PlayerId],
) -> u32 {
    if seats.is_empty() {
        return 0;
    }
    let mut count = 0_u32;
    for record in &state.per_turn.sacrificed_permanents.items {
        if seats.contains(&record.controller)
            && matches_with_context(filter, state, &record.snapshot, you, context)
        {
            count = count.saturating_add(1);
        }
    }
    count
}
