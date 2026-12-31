#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn decide_whether_to_return_the_equipment_at_the_end_step() {
    use baylee_engine::turn::Step;
    let card = index::TIANA_SHIP_S_CARETAKER;
    for (revision, accept) in [(8, true), (RULES_REVISION, true), (RULES_REVISION, false)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::LIGHTNING_GREAVES],
            &[],
            &[index::SHATTER],
            &[],
        );
        let boots = lk::obj(&e, P0, index::LIGHTNING_GREAVES);
        lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        cast_with_floating(&mut e, P0, index::SHATTER);
        lk::aim(&mut e, &[boots], &[]);
        lk::go_on(&mut e);
        if revision < 9 {
            lk::may(&mut e, P0, true);
        }
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, boots), Zone::Graveyard);
        lk::to_step(&mut e, P0, Step::End);
        lk::go_on(&mut e);
        if revision >= 9 {
            lk::may(&mut e, P0, accept);
        }
        lk::settle(&mut e);
        assert_eq!(
            lk::zone_of(&e, boots),
            if accept { Zone::Hand } else { Zone::Graveyard }
        );
    }
}

#[test]
fn an_equipment_that_left_and_returned_to_the_graveyard_is_a_different_card() {
    use baylee_engine::{event::Cause, turn::Step, zone::ZonePosition};
    let mut e = lk::game_now(
        SEED,
        &[index::TIANA_SHIP_S_CARETAKER, index::LIGHTNING_GREAVES],
        &[],
        &[index::SHATTER],
        &[],
    );
    let boots = lk::obj(&e, P0, index::LIGHTNING_GREAVES);
    lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, P0, index::SHATTER, &[boots], &[]);
    assert_eq!(lk::zone_of(&e, boots), Zone::Graveyard);
    for zone in [ZoneLocation::Exile(P0), ZoneLocation::Graveyard(P0)] {
        e.dev_state_mut(P0)
            .unwrap()
            .move_object(boots, zone, ZonePosition::Top, Cause::Effect)
            .unwrap();
    }
    e.refresh_offer();
    lk::to_step(&mut e, P0, Step::End);
    lk::go_on(&mut e);
    if matches!(e.pending(), Pending::YesNo { .. }) {
        lk::may(&mut e, P0, true);
    }
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, boots), Zone::Graveyard);
}
