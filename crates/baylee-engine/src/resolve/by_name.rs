//! "Search its controller's graveyard, hand, and library for any number of
//! cards with the same name as that creature and exile them. Then that player
//! shuffles." ([`Effect::NameOf`], [`Effect::ExileNamed`]).
//!
//! [`Effect::NameOf`]: baylee_cards_dsl::Effect::NameOf
//! [`Effect::ExileNamed`]: baylee_cards_dsl::Effect::ExileNamed
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::state::CardLookup;
use baylee_core::ids::NameRef;

/// Notes the name the object has now. An object without one, which is face
/// down, leaves none, and nothing shares it.
pub(super) fn name_of(state: &GameState, res: &mut Resolution, card: TargetSpec) {
    res.subject.called = zones::moving_objects(state, res, card)
        .first()
        .and_then(|&card| state.object(card))
        .map(|card| card.characteristics().name);
}

/// Notes the name of the card the enclosing capture remembers. Where it
/// remembers none the quality is undefined: the search that follows looks
/// through the zones, finds nothing and shuffles (CR 701.23c).
pub(super) fn name_of_remembered(state: &GameState, res: &mut Resolution) {
    let card = res.subject.remembered().and_then(<[_]>::first).copied();
    res.subject.named = None;
    res.subject.called = card.map(|card| {
        state
            .object(card.reference.object)
            .filter(|object| object.version == card.reference.version)
            .map_or(card.lki.name, |object| object.characteristics().name)
    });
}

/// Whether a card in a graveyard, a hand or a library has the name. A split
/// card has the names of both halves there (CR 709.4a), and an object here
/// only the first.
fn has_name(state: &GameState, card: ObjectId, name: NameRef) -> bool {
    let called = state.names.get(name);
    !called.is_empty()
        && state.object(card).is_some_and(|object| {
            object.characteristics().name == name
                || object
                    .card
                    .and_then(|card| state.bases.card(card.index))
                    .is_some_and(|def| {
                        (def.is_split_spell_card() || object.doors.is_room())
                            && def.faces.iter().any(|face| face.name == called)
                    })
        })
}

/// Looks through the three zones and asks which cards are exiled. "All
/// cards" leaves no choice among those everybody sees; what lies in a hidden
/// zone may stay unfound (CR 701.23b).
pub(super) fn search(
    state: &mut GameState,
    res: &mut Resolution,
    whose: PlayerRel,
    most: Option<u8>,
    all: bool,
    from_hand: bool,
) -> Option<Pending> {
    // What the search does not exile is not "exiled this way", whatever else
    // changes zones meanwhile.
    remembered::note_captured_empty(res);
    let you = res.controller;
    let player = players_of(whose, state, you, res).first().copied()?;
    if state.has_left(player) {
        return None;
    }
    let library = if search::allowed(state, res, player, you) {
        state.journal.record(if player == you {
            GameEvent::LibrarySearched { player: you }
        } else {
            GameEvent::OtherLibrarySearched { player: you }
        });
        search::inspected_cards(state, player, you)
    } else {
        Vec::new()
    };
    let name = res.rule_context().resolved_name;
    let bearing = |cards: &[ObjectId]| -> Vec<ObjectId> {
        cards
            .iter()
            .copied()
            .filter(|&card| name.is_some_and(|name| has_name(state, card, name)))
            .collect()
    };
    let mut buried = bearing(state.zones.list(ZoneLocation::Graveyard(player)));
    let mut options = bearing(state.zones.list(ZoneLocation::Hand(player)));
    options.extend(bearing(&library));
    if !all {
        options.splice(0..0, buried.drain(..));
    }
    if options.is_empty() {
        finish(state, res, player, buried, from_hand);
        return None;
    }
    let max = most
        .unwrap_or(u8::MAX)
        .min(u8::try_from(options.len()).unwrap_or(u8::MAX));
    res.awaiting = Some(AwaitingOp::ExileNamed {
        player,
        buried,
        from_hand,
    });
    Some(Pending::ChooseCards {
        player: you,
        options,
        min: 0,
        max,
        prompt: ChoicePrompt::SearchLibraryOrGraveyard,
        total: None,
    })
}

/// Exiles the cards and has the player shuffle. The enclosing capture
/// remembers what left the hand where the card counts that, and every card
/// where it does not.
pub(super) fn finish(
    state: &mut GameState,
    res: &mut Resolution,
    player: PlayerId,
    cards: Vec<ObjectId>,
    from_hand: bool,
) {
    let mut exiled = Vec::new();
    for card in cards {
        let was = state.object(card).map(|card| card.zone);
        search::put_found(state, player, card, SearchDest::Exile);
        let there = state
            .object(card)
            .is_some_and(|card| card.zone == crate::zone::Zone::Exile);
        if there && (!from_hand || was == Some(crate::zone::Zone::Hand)) {
            exiled.push(card);
        }
    }
    res.subject.note_captured_ids(&exiled);
    search::finish_shuffle(state, res, player);
}
