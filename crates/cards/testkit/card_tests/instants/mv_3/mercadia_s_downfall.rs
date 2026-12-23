//! Mercadia's Downfall: the defender's fancy lands arm every attacker.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2c1201b2-5036-4e68-b36d-cdaf54b4993d")
}

/// "Each attacking creature gets +1/+0 until end of turn for each nonbasic land defending player
/// controls."
#[test]
fn attackers_count_the_defenders_nonbasic_lands_and_no_others() {
    let (bears, giant, ogre) = (index::GRIZZLY_BEARS, index::HILL_GIANT, gray_ogre());
    let mine = [bears, giant, ogre, index::STRIP_MINE];
    let theirs = [index::STRIP_MINE, index::MISHRA_S_FACTORY, swamp(), bears];
    let mut e = kit::game_now(SEED, &mine, &theirs, &[card()], &[]);
    let [bear, giant, ogre] = [bears, giant, ogre].map(|c| kit::obj(&e, P0, c));
    let theirs = kit::obj(&e, P1, bears);
    kit::attack(&mut e, &[bear, giant]);
    kit::block(&mut e, &[]);
    kit::to_step(&mut e, P0, Step::DeclareBlockers);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(pt(&e, bear), (4, 2));
    assert_eq!(pt(&e, giant), (5, 3));
    assert_eq!(pt(&e, ogre), (2, 2), "it stayed at home");
    assert_eq!(pt(&e, theirs), (2, 2));
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 11);
}

/// Until rules revision 5 the card was a stub, and a game below 6 plays it as
/// one (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_plays_the_stub() {
    assert!(kit::silent_at(5, card()));
}
