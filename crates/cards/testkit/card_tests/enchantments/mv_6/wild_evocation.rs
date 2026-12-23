//! Wild Evocation: each upkeep a random card of that player's hand is put
//! onto the battlefield or cast for nothing.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("9cf1af53-ab9f-4cce-bdb5-2c13b805523d")
}

/// "At the beginning of each player's upkeep, that player reveals a card at
/// random from their hand. If it's a land card, the player puts it onto the
/// battlefield."
#[test]
fn a_revealed_land_enters_under_that_player() {
    let forest = index::FOREST;
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[forest]);
    let land = in_hand(&e, P1, forest).unwrap();
    kit::to_step(&mut e, P1, baylee_engine::turn::Step::Draw);
    assert_eq!(on_battlefield(&e, P1, forest), Some(land));
}

/// "Otherwise, the player casts it without paying its mana cost if able."
#[test]
fn a_revealed_spell_has_to_be_cast_for_nothing() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[bears]);
    let spell = in_hand(&e, P1, bears).unwrap();
    assert_eq!(kit::card_choice(&mut e), (P1, vec![spell]));
    assert!(
        matches!(e.pending(), Pending::ChooseCards { min: 1, max: 1, .. }),
        "no choice"
    );
    kit::choose(&mut e, &[spell]);
    kit::settle(&mut e);
    assert_eq!(on_battlefield(&e, P1, bears), Some(spell));
    assert_eq!(e.state().turn.active, P1);
}
