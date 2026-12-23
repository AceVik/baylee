//! Parts of an entry that move or show cards: one choice among cards and what
//! is done with them ([`EnterModifier::Cards`]), milling and discarding a hand
//! (CR 614.1c, 614.12a).
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::{Amount, EntryCards, EntryCount, EntryDeed, EntryFrom, EntryReward};
use baylee_core::ids::DamageSourceRef;
use baylee_core::types::TypeSet;

/// Does what `modifier` says before the permanent enters, or asks for it.
pub(super) fn apply(
    state: &mut GameState,
    entry: &mut Attempt,
    modifier: EnterModifier,
) -> Option<(Question, Pending)> {
    match modifier {
        EnterModifier::Cards(spec) => {
            if let Some(pending) = question(state, entry, spec, &[]) {
                let chosen = Vec::new();
                return Some((Question::Cards { spec, chosen }, pending));
            }
            settle(state, entry, spec, &[]);
        }
        EnterModifier::Mill(amount) => {
            let count = number(state, entry, &amount);
            let since = state.journal.last_seq();
            state.mill_top(
                entry.controller,
                usize::try_from(count).unwrap_or(usize::MAX),
            );
            crate::graveyard_order::capture(state, since);
            refresh(state);
        }
        EnterModifier::DiscardHand => {
            let hand = others(state, entry, ZoneLocation::Hand(entry.controller));
            if !hand.is_empty() && state.discard_top_source(entry.controller).is_some() {
                let pending = destination(entry.controller, &hand);
                return Some((Question::DiscardHand { hand }, pending));
            }
            discard(state, entry, &hand);
        }
        EnterModifier::AttachedTo(filter) => {
            let options: Vec<_> = state
                .battlefield_seen()
                .filter(|id| {
                    let object = state.object(entry.object);
                    let host = state.object(*id);
                    object.zip(host).is_some_and(|(object, host)| {
                        crate::eval::matches(filter, state, host, entry.controller, object.id)
                            && crate::resolve::attachment_fits(state, object, *id)
                    })
                })
                .collect();
            return (!options.is_empty()).then(|| {
                let pending = Pending::ChooseCards {
                    player: entry.controller,
                    options,
                    min: 1,
                    max: 1,
                    prompt: ChoicePrompt::NewHost { aura: entry.object },
                    total: None,
                };
                (Question::AuraHost, pending)
            });
        }
        _ => {}
    }
    None
}

/// "As this enters" amounts read the spell it was, and one that was no spell
/// was neither kicked nor given an X (CR 107.3m, 400.7d).
fn number(state: &mut GameState, entry: &Attempt, amount: &Amount) -> u32 {
    let was_spell =
        |o: &crate::object::GameObject| o.zone == Zone::Stack || entry.copy == CopyStatus::Handled;
    if let Some(object) = state.object_mut(entry.object)
        && !was_spell(object)
    {
        object.x_value = 0;
        object.times_kicked = 0;
    }
    let x = state.object(entry.object).map(|o| o.x_value);
    crate::eval::amount(amount, state, entry.controller, entry.object, x)
}

/// The board the next part of the entry reads, without this one's private
/// evaluation scope cached into it.
fn refresh(state: &mut GameState) {
    let evaluating = state.entries.evaluating_player.take();
    state.refresh_characteristics();
    state.entries.evaluating_player = evaluating;
}

/// The cards of a zone without the ones that are entering.
fn others(state: &GameState, entry: &Attempt, zone: ZoneLocation) -> Vec<ObjectId> {
    let entering = unavailable(state);
    state
        .zones
        .list(zone)
        .iter()
        .copied()
        .filter(|id| *id != entry.object && !entering.contains(id))
        .collect()
}

fn candidates(
    state: &GameState,
    entry: &Attempt,
    spec: &EntryCards,
    chosen: &[ObjectId],
) -> Vec<ObjectId> {
    let you = entry.controller;
    let cards = match spec.from {
        EntryFrom::Hand => others(state, entry, ZoneLocation::Hand(you)),
        EntryFrom::Graveyard => others(state, entry, ZoneLocation::Graveyard(you)),
        EntryFrom::Battlefield => others(state, entry, ZoneLocation::Battlefield)
            .into_iter()
            .filter(|id| {
                state.object(*id).is_some_and(|o| {
                    o.controller == you
                        && !o.status.contains(crate::object::Status::PHASED_OUT)
                        && (spec.deed != EntryDeed::Sacrifice || state.can_be_sacrificed(*id, None))
                })
            })
            .collect(),
        EntryFrom::OpponentsExile => state
            .players
            .iter()
            .map(|player| player.id)
            .filter(|&player| state.is_opponent(player, you))
            .flat_map(|player| others(state, entry, ZoneLocation::Exile(player)))
            .filter(|id| {
                state
                    .object(*id)
                    .is_some_and(crate::object::GameObject::is_card)
            })
            .collect(),
    };
    cards
        .into_iter()
        .filter(|id| !chosen.contains(id))
        .filter(|id| {
            state
                .object(*id)
                .is_some_and(|o| crate::eval::matches(spec.filter, state, o, you, entry.object))
        })
        .collect()
}

/// The next question of the choice, given what is chosen already; nothing if
/// it is over or there is nothing to choose.
pub(super) fn question(
    state: &GameState,
    entry: &Attempt,
    spec: &EntryCards,
    chosen: &[ObjectId],
) -> Option<Pending> {
    let options = candidates(state, entry, spec, chosen);
    let there = u8::try_from(options.len()).unwrap_or(u8::MAX);
    let (min, max) = match (spec.count, chosen.len()) {
        (EntryCount::UpTo(most), 0) => (0, most.min(there)),
        (EntryCount::Exactly(count), 0) => (count.min(there), count.min(there)),
        // Whether at all, by naming the first; then the others.
        (EntryCount::AllOrNone(count), 0) => (0, u8::from(count > 0 && there >= count)),
        (EntryCount::AllOrNone(count), 1) => (count - 1, count - 1),
        _ => return None,
    };
    (max > 0).then_some(Pending::ChooseCards {
        player: entry.controller,
        options,
        min,
        max,
        prompt: match spec.deed {
            EntryDeed::Reveal => ChoicePrompt::Amplify,
            EntryDeed::ReturnToHand => ChoicePrompt::CostReturn,
            EntryDeed::Sacrifice => ChoicePrompt::CostSacrifice,
            EntryDeed::Exile => ChoicePrompt::CostExile,
            EntryDeed::IntoGraveyard => ChoicePrompt::PutIntoGraveyard,
        },
        total: None,
    })
}

/// Does to `chosen` what the choice is for, all at the same time, and notes
/// what the permanent gets.
pub(super) fn settle(
    state: &mut GameState,
    entry: &mut Attempt,
    spec: &EntryCards,
    chosen: &[ObjectId],
) {
    let size = |of: fn(&crate::object::Characteristics) -> Option<i16>| {
        chosen
            .iter()
            .filter_map(|id| state.object(*id).and_then(|o| of(o.characteristics())))
            .fold(0_i16, i16::saturating_add)
    };
    let (power, toughness) = (size(|c| c.power), size(|c| c.toughness));
    match spec.deed {
        EntryDeed::Reveal if chosen.is_empty() => {}
        EntryDeed::Reveal => {
            state.journal.record(GameEvent::Revealed {
                player: entry.controller,
                cards: chosen.to_vec(),
            });
        }
        EntryDeed::Sacrifice => sacrifice(state, chosen),
        EntryDeed::ReturnToHand => {
            move_all(state, chosen, ZoneLocation::Hand);
        }
        EntryDeed::IntoGraveyard => {
            move_all(state, chosen, ZoneLocation::Graveyard);
        }
        EntryDeed::Exile => {
            let exiled = move_all(state, chosen, ZoneLocation::Exile);
            entry.exiled.extend(exiled);
        }
    }
    let you = entry.controller;
    let count = u16::try_from(chosen.len()).unwrap_or(u16::MAX);
    match spec.reward {
        EntryReward::Nothing => {}
        EntryReward::CounterEach(kind) if count > 0 => {
            entry.counters.push((Some(you), kind, count));
        }
        EntryReward::CounterEach(_) => {}
        EntryReward::Counters {
            kind,
            amount,
            or_if,
        } => {
            if count > 0
                || or_if.is_some_and(|condition| {
                    crate::eval::condition_holds(state, you, entry.object, *condition)
                })
            {
                entry.counters.push((Some(you), kind, amount));
            }
        }
        EntryReward::TotalSize => {
            entry
                .entry_type_pt
                .push((TypeSet::EMPTY, &[], power, toughness));
        }
    }
    refresh(state);
}

/// Moves the cards as one event, each to its owner's zone, and says which
/// arrived there.
fn move_all(
    state: &mut GameState,
    cards: &[ObjectId],
    to: fn(PlayerId) -> ZoneLocation,
) -> Vec<DamageSourceRef> {
    let since = state.journal.last_seq();
    let departures: Vec<_> = cards
        .iter()
        .map(|&id| state.departure_snapshot(id))
        .collect();
    let mut arrived = Vec::with_capacity(cards.len());
    for (&id, departure) in cards.iter().zip(departures) {
        let Some(owner) = state.object(id).map(|o| o.owner) else {
            continue;
        };
        let _ = state.move_object_with_departure(
            id,
            to(owner),
            ZonePosition::Top,
            Cause::Effect,
            departure,
        );
        if state.object(id).is_some_and(|o| o.zone == to(owner).zone()) {
            arrived.extend(state.source_identity(id));
        }
    }
    crate::graveyard_order::capture(state, since);
    arrived
}

/// Links the cards exiled for the entry to the permanent it became.
pub(super) fn link(state: &mut GameState, host: ObjectId, exiled: &[DamageSourceRef]) {
    let Some(source) = state.source_identity(host) else {
        return;
    };
    let acquisition = state
        .object(host)
        .map_or(0, crate::object::GameObject::rules_acquisition);
    for card in exiled {
        let Some(object) = state
            .object_mut(card.object)
            .filter(|o| o.zone == Zone::Exile && o.version == card.version && o.is_card())
        else {
            continue;
        };
        object.riders.extend([
            crate::object::Rider::Linked { host, until: None },
            crate::object::Rider::ExiledWith {
                host,
                version: u16::try_from(source.version).unwrap_or(u16::MAX),
            },
            crate::object::Rider::LinkedExile {
                source,
                acquisition,
            },
        ]);
        state.remember_link(card.object, source);
    }
    state.invalidate_projections();
}

/// Library of Leng's question for a whole hand.
pub(super) fn destination(player: PlayerId, hand: &[ObjectId]) -> Pending {
    let all = u32::try_from(hand.len()).unwrap_or(u32::MAX);
    Pending::Arrange {
        player,
        cards: hand.to_vec(),
        piles: vec![
            ArrangePile::up_to(ArrangePlace::Graveyard, all),
            ArrangePile::up_to(ArrangePlace::LibraryTop, all),
        ],
        prompt: ArrangePrompt::DiscardToLibrary,
    }
}

/// Discards the hand, some of it on top of the library if so answered.
pub(super) fn discard_arranged(
    state: &mut GameState,
    entry: &Attempt,
    hand: &[ObjectId],
    piles: &[Vec<ObjectId>],
) {
    let top = piles.get(1).map_or(&[][..], Vec::as_slice);
    let graveyard: Vec<_> = hand
        .iter()
        .copied()
        .filter(|card| !top.contains(card))
        .collect();
    state.record_discard_answers(&graveyard, top, &BTreeSet::new());
    discard(state, entry, hand);
}

fn discard(state: &mut GameState, entry: &Attempt, hand: &[ObjectId]) {
    let since = state.journal.last_seq();
    let player = entry.controller;
    for &card in hand {
        state.discard_card(card, player, Cause::Effect, Some(player));
    }
    crate::graveyard_order::capture(state, since);
    refresh(state);
}
