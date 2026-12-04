use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{GIANT_GROWTH, GRIZZLY_BEARS, SHOCK, UNSUMMON};

#[test]
fn nomads_en_kor_redirect_one_noncombat_point_to_your_creature_and_then_stop() {
    let nomads = card_index("b8d395a3-0bfe-45c3-bb3a-820d4f235b88");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[nomads, GRIZZLY_BEARS],
        &[GRIZZLY_BEARS],
        &[GIANT_GROWTH, SHOCK, SHOCK],
        &[],
    );
    let source = lk::obj(&engine, p0, nomads);
    let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
    let enemy = lk::obj(&engine, p1, GRIZZLY_BEARS);
    activate(&mut engine, p0, nomads, 0);
    assert!(
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![enemy],
                    players: vec![]
                }
            )
            .is_err()
    );
    aim_at(&mut engine, p0, bear);
    lk::settle(&mut engine);

    lk::float(
        &mut engine,
        p0,
        &[(ManaColor::Green, 1), (ManaColor::Red, 2)],
    );
    lk::cast_at(&mut engine, p0, GIANT_GROWTH, &[source], &[]);
    lk::cast_at(&mut engine, p0, SHOCK, &[source], &[]);
    assert_eq!(lk::damage_on(&engine, source), 1);
    assert_eq!(lk::damage_on(&engine, bear), 1);
    lk::cast_at(&mut engine, p0, SHOCK, &[source], &[]);
    assert_eq!(lk::damage_on(&engine, source), 3);
    assert_eq!(lk::damage_on(&engine, bear), 1);
}

#[test]
fn nomads_en_kor_do_not_redirect_after_cleanup_or_to_a_creature_that_leaves() {
    let nomads = card_index("b8d395a3-0bfe-45c3-bb3a-820d4f235b88");
    let (p0, p1) = (lk::P0, lk::P1);
    for bounce in [true, false] {
        let mut engine = lk::game(SEED, &[nomads, GRIZZLY_BEARS], &[], &[SHOCK, UNSUMMON], &[]);
        let source = lk::obj(&engine, p0, nomads);
        let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
        lk::use_ability(&mut engine, p0, nomads, 0, &[bear], &[]);
        if bounce {
            lk::float(&mut engine, p0, &[(ManaColor::Blue, 1)]);
            lk::cast_at(&mut engine, p0, UNSUMMON, &[bear], &[]);
        } else {
            reach_their_main_phase(&mut engine, p1);
            pass_until(&mut engine, |e| at_rest(e, p0));
        }

        lk::float(&mut engine, p0, &[(ManaColor::Red, 1)]);
        lk::cast_at(&mut engine, p0, SHOCK, &[source], &[]);
        assert_eq!(in_graveyard(&engine, p0, nomads), Some(source));
        assert_eq!(lk::damage_on(&engine, bear), 0);
    }
}
