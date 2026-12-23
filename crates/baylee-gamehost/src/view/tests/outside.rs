//! Cards outside the game (CR 400.11) in a view: only their owner sees them,
//! and only while they may play one.

use super::*;

fn named(name: &str) -> DeckEntry {
    DeckEntry {
        rule_print: None,
        choices: baylee_core::card_metadata::DeckChoices::default(),
        card: baylee_cards::decks::by_name(name).unwrap(),
        print: PrintRef::new(0),
    }
}

/// The Holodeck on the battlefield of seat 0, in their first main phase, with
/// an Ornithopter and a Lightning Bolt outside the game.
fn table(board: &[&str]) -> Engine<Registry> {
    let mut preset = mixed_print_preset();
    preset.seats[0].starting_battlefield = board.iter().map(|name| named(name)).collect();
    preset.seats[0].sideboard = ["Ornithopter", "Lightning Bolt"].map(named).to_vec();
    preset.seats[1].sideboard = vec![named("Ornithopter")];
    let mut engine = Engine::new(&preset, Registry).expect("game starts");
    settle(&mut engine, None);
    engine
}

fn shown(engine: &Engine<Registry>, viewer: u8, ctx: &SeatContext<'_>) -> Vec<String> {
    let pending = Some(engine.pending());
    let view = player_view(engine.state(), PlayerId::new(viewer), 0, pending, ctx, &[]);
    view.looking_at
        .into_iter()
        .map(|card| card.name.to_string())
        .collect()
}

/// The owner is shown exactly what they may play, and nobody else anything:
/// not the opponent, and not a player who controls them (CR 724.4: "it's
/// visible only to that player, not the controller of the player").
#[test]
fn only_the_owner_sees_the_card_they_may_play() {
    let engine = table(&["The Holodeck"]);
    let me = PlayerId::new(0);
    assert_eq!(shown(&engine, 0, &SeatContext::default()), ["Ornithopter"]);
    assert!(shown(&engine, 1, &SeatContext::default()).is_empty());
    let controller = SeatContext {
        awaiting: Some(PlayerId::new(1)),
        decision_player: Some(me),
        controlled_players: [me].into_iter().collect(),
        ..SeatContext::default()
    };
    assert!(shown(&engine, 1, &controller).is_empty());
}

/// Nothing is shown without the permission, and nothing once it is used.
#[test]
fn nothing_is_shown_that_may_not_be_played() {
    let engine = table(&[]);
    assert!(shown(&engine, 0, &SeatContext::default()).is_empty());

    let mut engine = table(&["The Holodeck"]);
    let me = PlayerId::new(0);
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("a main phase: {:?}", engine.pending());
    };
    let card = legal.castable[0];
    engine
        .apply(me, PlayerAction::CastSpell { card })
        .expect("offered");
    assert!(shown(&engine, 0, &SeatContext::default()).is_empty());
}
