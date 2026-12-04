use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{GRIZZLY_BEARS, HILL_GIANT, UNSUMMON, WALL_OF_STONE};
use baylee_engine::choice::NumberPrompt;

#[test]
fn elven_rite_divides_two_counters_without_reassigning_an_illegal_targets_share() {
    let rite = card_index("755dbf29-7484-444f-b5df-29ec4b4bbc82");
    let (p0, p1) = (lk::P0, lk::P1);
    for bounce in [false, true] {
        let mut engine = lk::game(
            SEED,
            &[GRIZZLY_BEARS],
            &[HILL_GIANT, WALL_OF_STONE],
            &[rite],
            &[UNSUMMON],
        );
        let bear = lk::obj(&engine, p0, GRIZZLY_BEARS);
        let giant = lk::obj(&engine, p1, HILL_GIANT);
        let wall = lk::obj(&engine, p1, WALL_OF_STONE);
        lk::float(&mut engine, p0, &[(ManaColor::Green, 2)]);
        cast_with_floating(&mut engine, p0, rite);
        for objects in [vec![], vec![bear, giant, wall]] {
            assert!(
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseTargets {
                            objects,
                            players: vec![]
                        }
                    )
                    .is_err()
            );
        }
        lk::aim(&mut engine, &[bear, giant], &[]);
        let Pending::ChooseNumber {
            player,
            min: 1,
            max: 1,
            reason:
                NumberPrompt::DivideCounters {
                    kind: CounterKind::P1P1,
                    ..
                },
        } = engine.pending()
        else {
            panic!("expected to assign one counter to the first of two targets");
        };
        assert_eq!(*player, p0);
        engine.apply(p0, PlayerAction::ChooseNumber(1)).unwrap();
        assert_eq!(pt(&engine, bear), (2, 2));
        assert_eq!(pt(&engine, giant), (3, 3));

        if bounce {
            engine.apply(p0, PlayerAction::PassPriority).unwrap();
            lk::float(&mut engine, p1, &[(ManaColor::Blue, 1)]);
            lk::cast_at(&mut engine, p1, UNSUMMON, &[giant], &[]);
            assert_eq!(in_hand(&engine, p1, HILL_GIANT), Some(giant));
        } else {
            lk::settle(&mut engine);
            assert_eq!(pt(&engine, giant), (4, 4));
        }
        assert_eq!(pt(&engine, bear), (3, 3));
        assert_eq!(pt(&engine, wall), (0, 8));
    }
}
