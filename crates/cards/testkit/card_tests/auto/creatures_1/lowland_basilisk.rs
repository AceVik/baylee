use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{HILL_GIANT, PLANAR_INCISION, RAKALITE, SOUL_S_FIRE};

#[test]
fn lowland_basilisks_noncombat_damage_waits_for_the_next_end_of_combat() {
    let basilisk = card_index("effe239e-ade0-4ee2-99d7-f93b2f5ef585");
    let (p0, p1) = (lk::P0, lk::P1);
    for (prevent, blink) in [(false, false), (true, false), (false, true)] {
        let mut engine = lk::game(
            SEED,
            &[basilisk, RAKALITE],
            &[HILL_GIANT],
            &[SOUL_S_FIRE, PLANAR_INCISION],
            &[],
        );
        let source = lk::obj(&engine, p0, basilisk);
        let giant = lk::obj(&engine, p1, HILL_GIANT);
        lk::through_combat(&mut engine);
        if prevent {
            lk::float(&mut engine, p0, &[(ManaColor::Colorless, 2)]);
            lk::use_ability(&mut engine, p0, RAKALITE, 0, &[giant], &[]);
        }
        lk::float(
            &mut engine,
            p0,
            &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
        );
        cast_with_floating(&mut engine, p0, SOUL_S_FIRE);
        aim_at(&mut engine, p0, source);
        aim_at(&mut engine, p0, giant);
        lk::settle(&mut engine);
        assert_eq!(lk::damage_on(&engine, giant), u16::from(!prevent));
        if blink {
            lk::float(
                &mut engine,
                p0,
                &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
            );
            lk::cast_at(&mut engine, p0, PLANAR_INCISION, &[giant], &[]);
            assert_eq!(pt(&engine, giant), (4, 4));
        }

        reach_their_main_phase(&mut engine, p1);
        assert_eq!(on_battlefield(&engine, p1, HILL_GIANT), Some(giant));
        assert_eq!(lk::damage_on(&engine, giant), 0);
        lk::through_combat(&mut engine);
        assert_eq!(
            in_graveyard(&engine, p1, HILL_GIANT),
            (!prevent && !blink).then_some(giant)
        );
    }
}
