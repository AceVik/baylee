use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{GRIZZLY_BEARS, PLANAR_INCISION, SHOCK, WALL_OF_STONE};
use baylee_engine::turn::Step;

#[test]
fn spirit_en_kor_redirects_one_combat_point_and_another_hit_stays_on_it() {
    let spirit = card_index("f066174a-a959-4365-920f-c04506d94a5a");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[GRIZZLY_BEARS],
        &[spirit, WALL_OF_STONE],
        &[SHOCK],
        &[],
    );
    let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
    let blocker = lk::obj(&engine, p1, spirit);
    let wall = lk::obj(&engine, p1, WALL_OF_STONE);

    lk::attack(&mut engine, &[bear]);
    lk::block(&mut engine, &[(blocker, bear)]);
    lk::to_step(&mut engine, p1, Step::DeclareBlockers);
    lk::use_ability(&mut engine, p1, spirit, 0, &[wall], &[]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::damage_on(&engine, blocker), 1);
    assert_eq!(lk::damage_on(&engine, wall), 1);
    assert_eq!(in_graveyard(&engine, p0, GRIZZLY_BEARS), Some(bear));

    lk::float(&mut engine, p0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut engine, p0, SHOCK, &[blocker], &[]);
    assert_eq!(in_graveyard(&engine, p1, spirit), Some(blocker));
    assert_eq!(lk::damage_on(&engine, wall), 1);
}

#[test]
fn spirit_en_kor_does_not_redirect_to_a_blinked_creature_or_after_cleanup() {
    let spirit = card_index("f066174a-a959-4365-920f-c04506d94a5a");
    let (p0, p1) = (lk::P0, lk::P1);
    for blink in [true, false] {
        let mut engine = lk::game(
            SEED,
            &[spirit, GRIZZLY_BEARS],
            &[],
            &[PLANAR_INCISION, SHOCK],
            &[],
        );
        let source = lk::obj(&engine, p0, spirit);
        let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
        lk::use_ability(&mut engine, p0, spirit, 0, &[bear], &[]);
        if blink {
            lk::float(
                &mut engine,
                p0,
                &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
            );
            lk::cast_at(&mut engine, p0, PLANAR_INCISION, &[bear], &[]);
            assert_eq!(pt(&engine, bear), (3, 3));
        } else {
            reach_their_main_phase(&mut engine, p1);
            pass_until(&mut engine, |e| at_rest(e, p0));
        }

        lk::float(&mut engine, p0, &[(ManaColor::Red, 1)]);
        lk::cast_at(&mut engine, p0, SHOCK, &[source], &[]);
        assert_eq!(in_graveyard(&engine, p0, spirit), Some(source));
        assert_eq!(lk::damage_on(&engine, bear), 0);
    }
}
