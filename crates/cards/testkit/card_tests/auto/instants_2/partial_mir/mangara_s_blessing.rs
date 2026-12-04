use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{CREMATE, LEYLINE_OF_THE_VOID, THOUGHTSEIZE};
use baylee_engine::turn::Step;

#[test]
fn mangara_s_blessing_gains_life_but_does_not_return_from_exile() {
    let blessing = card_index("5d9431de-7cf0-43d4-9b86-e0ef4a7756f9");
    for replace_discard in [false, true] {
        let opponent_board = if replace_discard {
            &[swamp(), LEYLINE_OF_THE_VOID][..]
        } else {
            &[swamp()][..]
        };
        let mut engine = lk::game(
            SEED,
            &[swamp()],
            opponent_board,
            &[blessing, CREMATE],
            &[THOUGHTSEIZE],
        );
        let card = in_hand(&engine, lk::P0, blessing).unwrap();
        reach_their_main_phase(&mut engine, lk::P1);
        cast_from_hand(&mut engine, lk::P1, THOUGHTSEIZE);
        engine
            .apply(lk::P1, PlayerAction::ChoosePlayer(lk::P0))
            .unwrap();
        pass_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == lk::P1),
        );
        engine
            .apply(
                lk::P1,
                PlayerAction::ChooseObjects {
                    objects: vec![card],
                },
            )
            .unwrap();

        if !replace_discard {
            pass_until(
                &mut engine,
                |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
            );
            assert!(!stack_is_empty(&engine));
            tap_all_mana(&mut engine, lk::P0);
            cast_with_floating(&mut engine, lk::P0, CREMATE);
            aim_at(&mut engine, lk::P0, card);
        }
        lk::settle(&mut engine);
        assert_eq!(engine.state().object(card).unwrap().zone, Zone::Exile);
        assert_eq!(lk::life(&engine, lk::P0), 22);
        pass_until(&mut engine, |e| e.state().turn.step == Step::End);
        lk::settle(&mut engine);
        assert_eq!(engine.state().object(card).unwrap().zone, Zone::Exile);
    }
}
