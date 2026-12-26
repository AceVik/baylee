//! What an administrator who follows a game unseen is shown: every hidden card
//! by what it is, and not one of them in anybody else's view.

use super::*;
use baylee_cards_dsl::FaceDownSpec;
use baylee_engine::event::Cause;
use baylee_engine::object::{Rider, Status};
use baylee_engine::zone::ZonePosition;
use baylee_view::HiddenCard;

fn entry(name: &str, print: u16) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).expect("a card of the pool"),
        print: PrintRef::new(print),
    }
}

const HAND: [&str; 2] = ["Lightning Bolt", "Counterspell"];
const LIBRARY: [&str; 4] = ["Grizzly Bears", "Giant Growth", "Dark Ritual", "Forest"];
const SIDEBOARD: [&str; 2] = ["Ornithopter", "Disenchant"];

/// Seat 0 holds, draws from and keeps outside the game cards nobody else has.
fn table() -> GameState {
    let mut preset = mixed_print_preset();
    let seat = &mut preset.seats[0];
    seat.starting_hand = Some(HAND.iter().map(|name| entry(name, 0)).collect());
    seat.deck = LIBRARY.iter().map(|name| entry(name, 1)).collect();
    seat.sideboard = SIDEBOARD.iter().map(|name| entry(name, 2)).collect();
    GameState::from_preset(&preset, &Registry).expect("the table is set")
}

fn names(cards: &[HiddenCard]) -> Vec<&str> {
    cards.iter().map(|card| card.name.as_str()).collect()
}

fn hidden(state: &GameState) -> baylee_view::AdministratorView {
    super::super::administrator_view(state, 7, Vec::new())
}

/// Hands in their order, the library from its top, the sideboard, and what a
/// card is with each.
#[test]
fn every_hand_library_and_sideboard_is_named_in_its_order() {
    let mut state = table();
    let me = PlayerId::new(0);
    let view = hidden(&state);
    assert_eq!(view.seq, 7);
    assert_eq!(view.seats.len(), 2);
    let seat = view.seat(me).expect("seat 0");
    assert_eq!(names(&seat.hand), HAND);
    let mut outside = names(&seat.sideboard);
    outside.sort_unstable();
    assert_eq!(outside, ["Disenchant", "Ornithopter"]);
    let mut library = names(&seat.library);
    library.sort_unstable();
    assert_eq!(
        library,
        ["Dark Ritual", "Forest", "Giant Growth", "Grizzly Bears"]
    );
    let bolt = &seat.hand[0];
    assert_eq!((bolt.mana_value, bolt.token), (1, None));
    assert!(bolt.types.contains(baylee_core::types::TypeSet::INSTANT));
    assert_eq!(
        bolt.card.map(|card| (card.index, card.print)),
        Some((entry("Lightning Bolt", 0).card, PrintRef::new(0)))
    );

    // The first of the library is the card that is drawn next, and the rest
    // moves up.
    let before = seat.library.clone();
    let top = *state
        .zones
        .list(ZoneLocation::Library(me))
        .last()
        .expect("a library");
    assert_eq!(before[0].id, top);
    state
        .move_object(
            top,
            ZoneLocation::Hand(me),
            ZonePosition::Top,
            Cause::Effect,
        )
        .expect("a draw");
    let after = hidden(&state);
    let seat = after.seat(me).expect("seat 0");
    assert_eq!(seat.library, before[1..]);
    assert!(seat.hand.iter().any(|card| card.id == top));
}

/// A permanent turned down is a nameless 2/2 to every rule and every other
/// viewer (CR 708.2a); an administrator is told the card under it, by the
/// handle its blank lies under. A card that lies face up is not listed.
#[test]
fn a_face_down_permanent_is_named_by_what_is_under_it() {
    let mut state = table();
    let me = PlayerId::new(0);
    let bears = *state
        .zones
        .list(ZoneLocation::Library(me))
        .iter()
        .find(|id| {
            let object = state.object(**id).expect("a card");
            state.names.get(object.base.name) == "Grizzly Bears"
        })
        .expect("the bears are in the library");
    state
        .move_object(
            bears,
            ZoneLocation::Battlefield,
            ZonePosition::Top,
            Cause::Effect,
        )
        .expect("the bears come");
    assert!(hidden(&state).face_down.is_empty(), "all lies face up");
    state.object_mut(bears).expect("the bears").kind = ObjectKind::Permanent;
    assert!(state.turn_permanent_face_down(bears, FaceDownSpec::DEFAULT));
    state.refresh_characteristics();

    let view = hidden(&state);
    assert_eq!(names(&view.face_down), ["Grizzly Bears"]);
    let card = view.face_down(bears).expect("by the blank's handle");
    assert_eq!(card.mana_value, 2);
    assert_eq!(
        card.card.map(|c| c.index),
        Some(entry("Grizzly Bears", 1).card)
    );
    let public = spectator_view(&state, 7, None, SeatSet::new(), SeatSet::new(), &[], &[]);
    let blank = public.battlefield.iter().find(|o| o.id == bears);
    let blank = blank.expect("the blank lies there");
    assert_eq!((blank.name.as_str(), blank.card), ("Face-down", None));
}

/// A card in exile that nobody may look at, not even its owner (CR 406.3), is
/// named all the same.
#[test]
fn a_card_exiled_face_down_is_named_although_no_player_may_look() {
    let mut state = table();
    let me = PlayerId::new(0);
    let top = *state
        .zones
        .list(ZoneLocation::Library(me))
        .last()
        .expect("a library");
    let name = state
        .names
        .get(state.object(top).expect("a card").base.name)
        .to_string();
    state
        .move_object(
            top,
            ZoneLocation::Exile(me),
            ZonePosition::Top,
            Cause::Effect,
        )
        .expect("it is exiled");
    let blank = state.bare_base(baylee_core::ids::NameRef::new(0));
    let object = state.object_mut(top).expect("the card");
    object.original_base = Some(std::sync::Arc::clone(&object.base));
    object.base = blank;
    object.cache.clear();
    object.status.insert(Status::FACE_DOWN);
    object.riders.push(Rider::ExileVisibility {
        seen: SeatSet::new(),
        follow_source: false,
    });
    state.refresh_characteristics();
    let view = hidden(&state);
    assert_eq!(names(&view.face_down), [name.as_str()]);
    assert_eq!(view.face_down[0].id, top);
}

/// A token has no card. It is named by its art key and its own name.
#[test]
fn a_face_down_token_is_named_by_the_token_it_is() {
    let mut state = table();
    let soldier = &baylee_cards::tokens::SOLDIER_1_1_WHITE;
    let name = state.names.intern("Soldier");
    let id = state.create_bare(
        PlayerId::new(1),
        ObjectKind::Permanent,
        name,
        ZoneLocation::Battlefield,
    );
    let token = state.object_mut(id).expect("the token");
    token.token = Some(soldier);
    token.status.insert(Status::FACE_DOWN);
    let view = hidden(&state);
    assert_eq!(names(&view.face_down), ["Soldier"]);
    assert_eq!(view.face_down[0].card, None);
    assert_eq!(
        view.face_down[0].token,
        Some(baylee_cards::tokens::token_id(soldier))
    );
}

/// A split card is named by both halves wherever it is not half cast
/// (CR 709.4a), as in its player's own hand.
#[test]
fn a_split_card_in_a_hand_has_both_its_names() {
    let mut preset = mixed_print_preset();
    preset.seats[1].starting_hand = Some(vec![entry("Fire // Ice", 0)]);
    let state = GameState::from_preset(&preset, &Registry).expect("the table is set");
    let view = hidden(&state);
    assert_eq!(names(&view.seats[1].hand), ["Fire // Ice"]);
}
