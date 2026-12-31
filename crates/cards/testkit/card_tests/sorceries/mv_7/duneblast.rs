#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn a_doctor_destroyed_with_the_bear_still_saves_it() {
    use baylee_cards_dsl::CounterKind;
    for (revision, zone) in [(8, Zone::Graveyard), (RULES_REVISION, Zone::Battlefield)] {
        let doctor = index::DR_MC_COY_SURLY_SURGEON;
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[doctor, index::GRIZZLY_BEARS],
            &[index::DUNEBLAST],
            &[],
        );
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        lk::set_counters(&mut e, bear, CounterKind::P1P1, 1);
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
        assert!(in_graveyard(&e, P1, doctor).is_some());
        assert_eq!(lk::zone_of(&e, bear), zone);
    }
}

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
