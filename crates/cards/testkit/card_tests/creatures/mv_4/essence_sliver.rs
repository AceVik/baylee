//! Essence Sliver, played: every Sliver's damage is life for whoever controls that Sliver.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1f35f5e3-ddd1-4293-96f8-1181bbda77eb")
}

#[test]
fn each_sliver_feeds_its_own_controller() {
    let mut e = kit::game_now(
        SEED,
        &[card(), muscle_sliver(), gray_ogre()],
        &[index::METALLIC_SLIVER],
        &[],
        &[],
    );
    let [essence, muscle, ogre] =
        [card(), muscle_sliver(), gray_ogre()].map(|c| kit::obj(&e, P0, c));
    let metallic = kit::obj(&e, P1, index::METALLIC_SLIVER);
    kit::attack(&mut e, &[essence, muscle, ogre]);
    kit::block(&mut e, &[(metallic, essence)]);
    kit::through_combat(&mut e);
    // Muscle Sliver makes every Sliver bigger: 4/4, 2/2 and 2/2.
    assert_eq!(kit::life(&e, P0), 26, "four and two; the Ogre is no Sliver");
    assert_eq!(kit::life(&e, P1), 18, "20 - 2 - 2 + 2 of its own Sliver");
}
