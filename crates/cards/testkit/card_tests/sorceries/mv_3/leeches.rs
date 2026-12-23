//! Leeches: the poison is drawn out, and every drop of it hurts.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0a265cb5-47c7-4e06-9030-602e17bedae5")
}

/// "Target player loses all poison counters. Leeches deals that much damage to that player."
#[test]
fn the_player_loses_the_poison_and_that_much_life() {
    for poison in [0, 4] {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
        for player in &mut e.dev_state_mut(P0).unwrap().players {
            player.poison = poison;
        }
        kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
        kit::announce(&mut e, P0, card(), 0, 0, &[], &[P1]);
        kit::settle(&mut e);
        assert_eq!(e.state().players[1].poison, 0);
        assert_eq!(kit::life(&e, P1), 20 - i32::from(poison));
        assert_eq!(e.state().players[0].poison, poison, "only the target");
        assert_eq!(kit::life(&e, P0), 20);
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
