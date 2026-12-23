//! Rhystic Lightning: four damage, or two for {2}.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f6d371e6-e25e-4820-8cf7-f692a4d9be11")
}

/// "Rhystic Lightning deals 4 damage to any target unless that permanent's controller or that
/// player pays {2}. If they do, Rhystic Lightning deals 2 damage to the permanent or player."
#[test]
fn paying_two_halves_the_damage_to_the_player() {
    for (pays, left) in [(true, 18), (false, 16)] {
        let mut e = kit::game_now(SEED, &[], &[swamp(), swamp()], &[card()], &[]);
        kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
        cast_with_floating(&mut e, P0, card());
        kit::aim(&mut e, &[], &[P1]);
        kit::pass_once(&mut e);
        tap_all_mana(&mut e, P1);
        assert_eq!(kit::until_asked(&mut e), P1);
        kit::yes_no(&mut e, pays);
        kit::settle(&mut e);
        assert_eq!(kit::life(&e, P1), left);
    }
}

/// The creature's controller is asked, whoever cast the spell.
#[test]
fn the_creatures_controller_is_asked() {
    let giant = index::HILL_GIANT;
    for pays in [true, false] {
        let mut e = kit::game_now(SEED, &[], &[giant, swamp(), swamp()], &[card()], &[]);
        let target = kit::obj(&e, P1, giant);
        kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
        cast_with_floating(&mut e, P0, card());
        kit::aim(&mut e, &[target], &[]);
        kit::pass_once(&mut e);
        tap_all_mana(&mut e, P1);
        assert_eq!(kit::until_asked(&mut e), P1);
        kit::yes_no(&mut e, pays);
        kit::settle(&mut e);
        assert_eq!(on_battlefield(&e, P1, giant).is_some(), pays);
    }
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
