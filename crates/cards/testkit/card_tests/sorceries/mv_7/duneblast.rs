#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_cutthroat_sees_the_other_death_when_nothing_is_spared() {
    let mut e = lk::game_at(
        RULES_REVISION,
        SEED,
        &[],
        &[index::ZULAPORT_CUTTHROAT, index::ZULAPORT_CUTTHROAT],
        &[index::DUNEBLAST],
        &[],
    );
    lk::float(
        &mut e,
        P0,
        &[
            (ManaColor::Green, 5),
            (ManaColor::Black, 1),
            (ManaColor::White, 1),
        ],
    );
    lk::cast_until_asked(&mut e, P0, index::DUNEBLAST);
    lk::choose(&mut e, &[]);
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (16, 24));
}
