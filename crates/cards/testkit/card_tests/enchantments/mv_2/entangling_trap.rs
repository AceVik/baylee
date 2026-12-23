//! Entangling Trap, played: any clash taps a creature, a clash won holds it down.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("229b1e23-8e91-46e8-b0c3-1c5b2c9411da")
}

fn after_the_clash(won: bool) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[gray_ogre()],
        &[index::RELEASE_THE_ANTS, index::CRAW_WURM],
        &[],
    );
    let ogre = kit::obj(&e, P1, gray_ogre());
    if won {
        kit::put_on_top(&mut e, P0, index::CRAW_WURM);
    }
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, index::RELEASE_THE_ANTS);
    kit::aim(&mut e, &[], &[P1]);
    kit::resolve_with(&mut e, &[ogre]);
    assert_eq!(kit::life(&e, P1), 19);
    assert!(kit::tapped(&e, ogre), "whoever won");
    (e, ogre)
}

#[test]
fn a_clash_won_keeps_the_creature_tapped() {
    let (mut e, ogre) = after_the_clash(true);
    kit::next_main(&mut e, P1);
    assert!(kit::tapped(&e, ogre), "it did not untap");
}

#[test]
fn a_clash_not_won_only_taps_it() {
    let (mut e, ogre) = after_the_clash(false);
    kit::next_main(&mut e, P1);
    assert!(
        !kit::tapped(&e, ogre),
        "it untapped in its controller's untap step"
    );
}
