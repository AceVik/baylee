#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn every_creature_left_out_of_the_choice_is_sacrificed_together() {
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &[index::ARCHFIEND_OF_DEPRAVITY],
        &[
            index::ZULAPORT_CUTTHROAT,
            index::ZULAPORT_CUTTHROAT,
            index::GRAY_OGRE,
        ],
        &[],
        &[],
    );
    let keep = lk::obj(&e, P1, index::GRAY_OGRE);
    assert_eq!(lk::card_choice(&mut e).0, P1);
    lk::choose(&mut e, &[keep]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, keep), Zone::Battlefield);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (16, 24));
}
