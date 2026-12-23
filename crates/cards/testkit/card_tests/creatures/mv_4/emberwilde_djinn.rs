//! Emberwilde Djinn: it serves whoever last paid it, in mana or in blood.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3e1a7146-75d5-499f-8718-303bc6ea139b")
}

/// "At the beginning of each player's upkeep, that player may pay {R}{R} or 2 life. If the player
/// does, they gain control of this creature."
#[test]
fn the_player_whose_upkeep_it_is_may_buy_it_either_way() {
    for (red, life) in [(true, 20), (false, 18)] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
        let djinn = kit::obj(&e, P0, card());
        kit::to_step(&mut e, P1, Step::Upkeep);
        kit::float(&mut e, P1, &[(ManaColor::Red, 2)]);
        assert_eq!(kit::until_asked(&mut e), P1);
        kit::yes_no(&mut e, red);
        if !red {
            assert_eq!(kit::until_asked(&mut e), P1);
            kit::yes_no(&mut e, true);
        }
        kit::settle(&mut e);
        assert_eq!(e.state().object(djinn).unwrap().controller, P1);
        assert_eq!(kit::life(&e, P1), life);
        assert_eq!(kit::pool_total(&e, P1), if red { 0 } else { 2 });
    }
}

/// Whoever pays nothing does not get it.
#[test]
fn unpaid_it_stays() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let djinn = kit::obj(&e, P0, card());
    kit::to_step(&mut e, P1, Step::Upkeep);
    kit::float(&mut e, P1, &[(ManaColor::Red, 2)]);
    for _ in 0..2 {
        kit::until_asked(&mut e);
        kit::yes_no(&mut e, false);
    }
    kit::settle(&mut e);
    assert_eq!(e.state().object(djinn).unwrap().controller, P0);
    assert_eq!(kit::life(&e, P1), 20);
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
