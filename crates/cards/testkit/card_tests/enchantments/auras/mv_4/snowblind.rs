//! Snowblind: the snow it looks at is its own side's, until it attacks.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3f8bfa3d-7490-4259-a403-d13585ed2f66")
}

/// "Enchanted creature gets -X/-Y. If that creature is attacking, X is the number of snow lands
/// defending player controls. Otherwise, X is the number of snow lands its controller controls. Y is
/// equal to X or to enchanted creature's toughness minus 1, whichever is smaller."
#[test]
fn it_counts_the_controllers_snow_at_home_and_the_defenders_in_attack() {
    let (bears, snow) = (index::GRIZZLY_BEARS, index::SNOW_COVERED_FOREST);
    let mine = [bears, snow, forest()];
    let theirs = [snow, snow, snow, bears];
    let mut e = kit::game_now(SEED, &mine, &theirs, &[card()], &[]);
    let bear = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    kit::cast_at(&mut e, P0, card(), &[bear], &[]);
    assert_eq!(pt(&e, bear), (1, 1), "one snow land of its own");

    kit::attack(&mut e, &[bear]);
    assert_eq!(pt(&e, bear), (-1, 1), "three over there, never below one");
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(pt(&e, bear), (1, 1));
}

/// It is the enchanted creature's side that counts, not the Aura's.
#[test]
fn an_opponents_creature_counts_its_controllers_snow() {
    let (bears, snow) = (index::GRIZZLY_BEARS, index::SNOW_COVERED_FOREST);
    let mut e = kit::game_now(SEED, &[snow], &[bears, snow, snow], &[card()], &[]);
    let bear = kit::obj(&e, P1, bears);
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    kit::cast_at(&mut e, P0, card(), &[bear], &[]);
    assert_eq!(pt(&e, bear), (0, 1));
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
