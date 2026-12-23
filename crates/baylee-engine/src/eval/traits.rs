//! What an object is by itself or in combat ([`baylee_cards_dsl::Trait`]).

use baylee_cards_dsl::{AbilityDef, CostPart, Trait};
use baylee_core::color::ColorSet;
use baylee_core::ids::PlayerId;
use baylee_core::mana::ManaSymbol;

use crate::object::{Characteristics, GameObject, Status};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::Zone;

/// Whether `obj` with `chars` is `what`, asked by `you` for `context.source`.
pub(super) fn is(
    what: Trait,
    state: &GameState,
    obj: &GameObject,
    chars: &Characteristics,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let this = context.source;
    match what {
        Trait::PowerParity { odd } => chars
            .power
            .is_some_and(|power| (power.rem_euclid(2) == 1) == odd),
        Trait::Nameless => chars.name == crate::state::NAMELESS,
        Trait::PhyrexianManaInCost => chars.mana_cost.symbols().any(|symbol| {
            matches!(
                symbol,
                ManaSymbol::Phyrexian(_) | ManaSymbol::HybridPhyrexian(_)
            )
        }),
        Trait::ColoredSymbols(n) => {
            super::amounts::mana_symbols_of(obj, ColorSet::ALL) >= u32::from(n)
        }
        Trait::TapAbility => {
            let taps = |cost: &baylee_cards_dsl::Cost| cost.parts.contains(&CostPart::TapSelf);
            obj.abilities(state.bases.as_ref())
                .iter()
                .any(|ability| match ability {
                    AbilityDef::Activated { cost, .. }
                    | AbilityDef::ActivatedConditional { cost, .. }
                    | AbilityDef::ModalActivated { cost, .. } => taps(cost),
                    _ => false,
                })
                || crate::effects::granted_activated(state, obj.id)
                    .any(|granted| taps(&granted.cost))
                || makes_mana_as_a_basic_type(chars)
        }
        Trait::ColorsMoreThanPaid(more) => {
            super::shares::colors_given_up(state, this).is_some_and(|colors| {
                u32::from(chars.colors.len()) == u32::from(colors.len()) + u32::from(more)
            })
        }
        Trait::ManaValueForController(cmp, amount) => cmp.holds(
            chars.mana_value(),
            super::amount_with_context(amount, state, obj.controller, context, None),
        ),
        Trait::PowerAtMostCountersOnSource(kind) => {
            let counters = super::last_battlefield_version(state, this)
                .and_then(|version| state.damage_source(this, Some(version)))
                .map_or(0, |source| source.counters.get(kind));
            chars
                .power
                .is_some_and(|power| i32::from(power) <= i32::from(counters))
        }
        Trait::OfSourceSecondColor => state
            .object_or_departed(this)
            .and_then(|source| {
                source.riders.iter().find_map(|rider| match rider {
                    crate::object::Rider::SecondChosenColor(color) => super::color_of_mana(*color),
                    _ => None,
                })
            })
            .is_some_and(|color| chars.colors.contains(color)),
        Trait::BlockingAttachedOfSource => state
            .object(this)
            .and_then(|source| source.attached_to)
            .is_some_and(|host| state.combat.is_blocking(obj.id, host)),
        Trait::InCombatWith(filter) => state
            .combat
            .blocked_by(obj.id)
            .into_iter()
            .chain(state.combat.blockers_of(obj.id))
            .filter_map(|id| state.object(id))
            .any(|other| super::matches_with_context(filter, state, other, you, context)),
        Trait::AttacksWithSource => {
            obj.id != this
                && state
                    .combat
                    .defender_of(obj.id)
                    .is_some_and(|defender| attacked_by_source(state, this) == Some(defender))
        }
        Trait::AttackingOrBlockingAlone => {
            if obj.zone == Zone::Battlefield {
                state.combat.is_alone(obj.id)
            } else {
                state.journal.was_alone_on_departure(obj.id, obj.version)
            }
        }
        Trait::TappedAsSpellIsCast => {
            obj.status.contains(Status::TAPPED)
                || state.object(this).is_some_and(|spell| {
                    spell.zone == Zone::Battlefield
                        || (spell.zone == Zone::Stack && spell.paid.is_some())
                })
        }
        Trait::SpellOfTurn { n, by_anyone } => {
            let items = &state.per_turn.cast_spells_this_turn.items;
            let as_spell = |version: u32| {
                version == obj.version
                    || (obj.zone == Zone::Battlefield && version.wrapping_add(1) == obj.version)
            };
            items
                .iter()
                .rposition(|record| {
                    record.source.object == obj.id && as_spell(record.source.version)
                })
                .is_some_and(|at| {
                    let caster = items[at].controller;
                    items[..=at]
                        .iter()
                        .filter(|record| by_anyone || record.controller == caster)
                        .count()
                        == usize::from(n)
                })
        }
    }
}

/// What the source attacks, or attacked as it left combat.
fn attacked_by_source(
    state: &GameState,
    this: baylee_core::ids::ObjectId,
) -> Option<crate::combat::Defender> {
    state.combat.defender_of(this).or_else(|| {
        state
            .journal
            .entries()
            .iter()
            .rev()
            .find_map(|entry| match entry.event {
                crate::event::GameEvent::BecameAttacker { object, defending } if object == this => {
                    Some(defending)
                }
                _ => None,
            })
    })
}

/// A land of a basic land type has "{T}: Add" one mana (CR 305.6), which no
/// ability list names.
fn makes_mana_as_a_basic_type(chars: &Characteristics) -> bool {
    use baylee_core::generated::subtypes::land;
    chars.types.contains(baylee_core::types::TypeSet::LAND)
        && [
            land::PLAINS,
            land::ISLAND,
            land::SWAMP,
            land::MOUNTAIN,
            land::FOREST,
        ]
        .into_iter()
        .any(|kind| chars.subtypes.contains(kind))
}

/// Whether `filter` asks about an amount of the object's controller, who is
/// the caster of a card that is about to be cast.
pub(crate) fn asks_its_controller(filter: &baylee_cards_dsl::Filter) -> bool {
    use baylee_cards_dsl::Filter;
    match filter {
        Filter::Is(Trait::ManaValueForController(..)) => true,
        Filter::And(parts) | Filter::Or(parts) => parts.iter().any(asks_its_controller),
        Filter::Not(inner) => asks_its_controller(inner),
        _ => false,
    }
}
