//! A quality two objects have in common ([`baylee_cards_dsl::Shared`]) and
//! what an object is compared with ([`baylee_cards_dsl::SharedWith`]).

use baylee_cards_dsl::{Filter, Shared, SharedWith};
use baylee_core::color::{Color, ColorSet};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};
use baylee_core::types::TypeSet;

use crate::event::{Cause, GameEvent, JournalEntry};
use crate::object::{Characteristics, GameObject, ObjectKind};
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::zone::{Zone, ZoneLocation};

/// The permanent types (CR 110.4).
const PERMANENT: TypeSet = TypeSet::ARTIFACT
    .union(TypeSet::BATTLE)
    .union(TypeSet::CREATURE)
    .union(TypeSet::ENCHANTMENT)
    .union(TypeSet::LAND)
    .union(TypeSet::PLANESWALKER);

/// Whether `a` and `b` have the quality in common.
fn common(what: Shared, a: &Characteristics, b: &Characteristics) -> bool {
    match what {
        Shared::CreatureType => super::target_pair::shares(a, b),
        Shared::CardType => a.types.intersects(b.types),
        Shared::PermanentType => a.types.intersection(b.types).intersects(PERMANENT),
        Shared::Color => a.colors.intersects(b.colors),
        Shared::ManaValue => a.mana_value() == b.mana_value(),
        Shared::Name => a.name != crate::state::NAMELESS && a.name == b.name,
    }
}

/// `id` as it is, or as it last existed on the battlefield (CR 608.2h).
fn as_it_was(state: &GameState, id: ObjectId) -> Option<&Characteristics> {
    let here = state
        .object(id)
        .filter(|object| matches!(object.zone, Zone::Battlefield | Zone::Stack));
    here.map(GameObject::characteristics)
        .or_else(|| state.last_known_characteristics(id))
        .or_else(|| {
            state
                .object_or_departed(id)
                .map(GameObject::characteristics)
        })
}

/// What asks: the resolving ability of `this` on top of the stack, else the
/// spell `this` itself ([`super::announced_x`] reads its X the same way).
fn paid_on(state: &GameState, this: ObjectId) -> Option<&GameObject> {
    state
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .and_then(|&top| state.object(top))
        .filter(|top| {
            top.kind == ObjectKind::AbilityOnStack
                && top.ability.is_some_and(|location| location.source == this)
        })
        .or_else(|| state.object(this))
}

/// The permanent whose effect gave `this` the ability of it that is resolving.
pub(super) fn grantor(state: &GameState, this: ObjectId) -> Option<DamageSourceRef> {
    paid_on(state, this)?
        .riders
        .iter()
        .find_map(|rider| match rider {
            crate::object::Rider::GrantedSource(grantor) => Some(*grantor),
            _ => None,
        })
}

/// The journal's entries of the payment for the ability `payer`, newest first:
/// what happened between the activation and whatever was activated, cast or
/// moved for another reason before it.
fn payment_of<'a>(
    state: &'a GameState,
    payer: &GameObject,
) -> impl Iterator<Item = &'a JournalEntry> + use<'a> {
    let entries = state.journal.entries();
    let activated = entries.iter().rposition(|entry| {
        matches!(entry.event, GameEvent::AbilityActivated { ability: Some(ability), .. }
            if ability.object == payer.id && ability.version == payer.version)
    });
    entries[..activated.unwrap_or(0)]
        .iter()
        .rev()
        .take_while(|entry| match entry.event {
            GameEvent::ZoneChanged { cause, .. } | GameEvent::ObjectTapped { cause, .. } => {
                cause == Cause::Cost
            }
            GameEvent::AbilityActivated { .. }
            | GameEvent::SpellCast { .. }
            | GameEvent::StepChanged { .. } => false,
            _ => true,
        })
}

/// Every object sacrificed, exiled or discarded for the cost of `payer`. A
/// spell's payment names what it took; an ability's leaves out a card exiled
/// from a hand, which the journal has.
fn given_up(state: &GameState, payer: &GameObject) -> Vec<DamageSourceRef> {
    let mut out: Vec<DamageSourceRef> = Vec::new();
    if let Some(paid) = payer.paid.as_ref() {
        out.extend(
            paid.sacrificed
                .map(|(object, version)| DamageSourceRef { object, version }),
        );
        out.extend(
            paid.sacrificed_many
                .iter()
                .map(|&(object, version, _)| DamageSourceRef { object, version }),
        );
        out.extend(paid.discarded.iter().copied());
    }
    let source = payer.ability.map(|location| location.source);
    for entry in payment_of(state, payer) {
        if let GameEvent::ZoneChanged { object, .. } = entry.event
            && Some(object) != source
            && !out.iter().any(|taken| taken.object == object)
            && let Some(now) = state.source_identity(object)
        {
            out.push(now);
        }
    }
    out
}

/// Every permanent tapped for the cost of `payer`, its source aside.
fn tapped(state: &GameState, payer: &GameObject) -> Vec<DamageSourceRef> {
    let source = payer.ability.map(|location| location.source);
    payment_of(state, payer)
        .filter_map(|entry| match entry.event {
            GameEvent::ObjectTapped { object, .. } if Some(object) != source => {
                entry.tap_observation.map(|seen| DamageSourceRef {
                    object,
                    version: seen.version,
                })
            }
            _ => None,
        })
        .collect()
}

/// `reference` as the incarnation it names, wherever that is by now.
fn incarnation(state: &GameState, reference: DamageSourceRef) -> Option<&Characteristics> {
    if let Some(object) = state
        .object(reference.object)
        .filter(|object| object.version == reference.version)
    {
        return Some(object.characteristics());
    }
    state
        .source_object(reference)
        .map(GameObject::characteristics)
        .or_else(|| as_it_was(state, reference.object))
}

/// Whether `obj` with `chars` shares the quality with what `with` names.
pub(super) fn shares(
    what: Shared,
    with: SharedWith,
    state: &GameState,
    obj: &GameObject,
    chars: &Characteristics,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let this = context.source;
    let same = |other: &Characteristics| common(what, chars, other);
    match with {
        SharedWith::Reference => context
            .reference
            .and_then(|id| as_it_was(state, id))
            .is_some_and(same),
        SharedWith::ExiledWithSource => {
            super::linked_exile_cards(state, you, context, None, &Filter::Any)
                .into_iter()
                .filter_map(|id| state.object(id))
                .any(|card| same(card.characteristics()))
        }
        SharedWith::PaidForCost | SharedWith::TappedForCost => {
            paid_on(state, this).is_some_and(|payer| {
                let taken = if with == SharedWith::TappedForCost {
                    tapped(state, payer)
                } else {
                    given_up(state, payer)
                };
                !taken.is_empty()
                    && taken
                        .into_iter()
                        .all(|object| incarnation(state, object).is_some_and(same))
            })
        }
        SharedWith::ManaSpent => {
            what == Shared::Color
                && paid_on(state, this)
                    .and_then(|payer| payer.paid.as_ref())
                    .is_some_and(|paid| paid.colors_spent.intersects(chars.colors))
        }
        SharedWith::AnotherPermanent(filter) => state.battlefield_seen().any(|id| {
            id != obj.id
                && state.object(id).is_some_and(|other| {
                    other.kind == ObjectKind::Permanent
                        && same(other.characteristics())
                        && super::matches_with_context(filter, state, other, you, context)
                })
        }),
        SharedWith::CardInYourGraveyard(filter) => state
            .zones
            .list(ZoneLocation::Graveyard(you))
            .iter()
            .filter_map(|&id| state.object(id))
            .any(|card| {
                card.is_card()
                    && same(card.characteristics())
                    && super::matches_with_context(filter, state, card, you, context)
            }),
        SharedWith::TopOfYourLibrary => state
            .zones
            .list(ZoneLocation::Library(you))
            .last()
            .and_then(|&id| state.object(id))
            .is_some_and(|card| same(card.characteristics())),
        SharedWith::AnotherCardInItsZone => obj
            .zone_owner
            .and_then(|owner| zone_of(obj.zone, owner))
            .is_some_and(|zone| {
                state
                    .zones
                    .list(zone)
                    .iter()
                    .filter(|&&id| id != obj.id)
                    .filter_map(|&id| state.object(id))
                    .any(|card| same(card.characteristics()))
            }),
        SharedWith::LastSpellThisTurn => state
            .per_turn
            .cast_spells_this_turn
            .items
            .last()
            .is_some_and(|record| same(record.snapshot.characteristics())),
        SharedWith::SpellThisTurn => state
            .per_turn
            .cast_spells_this_turn
            .items
            .iter()
            .any(|record| same(record.snapshot.characteristics())),
    }
}

/// A player's own zone, as the place its cards are listed under.
fn zone_of(zone: Zone, owner: PlayerId) -> Option<ZoneLocation> {
    match zone {
        Zone::Hand => Some(ZoneLocation::Hand(owner)),
        Zone::Graveyard => Some(ZoneLocation::Graveyard(owner)),
        Zone::Library => Some(ZoneLocation::Library(owner)),
        Zone::Exile => Some(ZoneLocation::Exile(owner)),
        _ => None,
    }
}

/// The colors of the one object given up for the cost of `this` or of its
/// resolving ability, as it last existed; `None` where there was none.
pub(super) fn colors_given_up(state: &GameState, this: ObjectId) -> Option<ColorSet> {
    let taken = given_up(state, paid_on(state, this)?);
    incarnation(state, *taken.first()?).map(|chars| chars.colors)
}

/// Every set of colors as "of one of these colors", by its bits.
static OF_THESE_COLORS: [Filter; 32] = {
    let mut out = [Filter::Not(&Filter::Any); 32];
    let mut bits = 1;
    while bits < 32 {
        let mut set = ColorSet::EMPTY;
        let mut at = 0;
        while at < 5 {
            if bits & (1 << at) != 0 {
                set = set.union(ColorSet::of(Color::ALL[at]));
            }
            at += 1;
        }
        out[bits] = Filter::HasColor(set);
        bits += 1;
    }
    out
};

/// `filter` as an effect keeps it past the resolution of the ability of
/// `this`: the mana spent on the ability is known only until then, so "that
/// shares a color with the mana spent" becomes those colors.
pub(crate) fn settled(
    state: &GameState,
    this: ObjectId,
    filter: &'static Filter,
) -> &'static Filter {
    if *filter != Filter::Shares(Shared::Color, SharedWith::ManaSpent) {
        return filter;
    }
    let spent = paid_on(state, this)
        .and_then(|payer| payer.paid.as_ref())
        .map_or(ColorSet::EMPTY, |paid| paid.colors_spent);
    let bits = (0..5)
        .filter(|&at| spent.contains(Color::ALL[at]))
        .fold(0_usize, |bits, at| bits | (1 << at));
    &OF_THESE_COLORS[bits]
}
