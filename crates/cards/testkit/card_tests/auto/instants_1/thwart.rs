use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn thwart_returns_three_islands_you_control_to_their_owners_hands() {
    let thwart = card_index("615a149a-2869-4b18-bbbe-9ec1825049d7");
    let (p0, p1) = (lk::P0, lk::P1);
    let bear = grizzly_bears();
    for borrowed_island in [false, true] {
        let mut engine = lk::game(
            SEED,
            &[forest(), forest(), island()],
            &[island(), island()],
            &[bear],
            &[thwart],
        );
        let other_owned = lk::obj(&engine, p0, island());
        if borrowed_island {
            engine
                .dev_state_mut(p0)
                .unwrap()
                .object_mut(other_owned)
                .unwrap()
                .set_controller(p1);
            engine.refresh_offer();
        }

        let spell = in_hand(&engine, p1, thwart).unwrap();
        cast_from_hand(&mut engine, p0, bear);
        let threatened = on_stack(&engine, bear).unwrap();
        engine.apply(p0, PlayerAction::PassPriority).unwrap();
        assert_eq!(
            priority_offer(&engine).castable.contains(&spell),
            borrowed_island
        );
        if !borrowed_island {
            continue;
        }

        cast_with_floating(&mut engine, p1, thwart);
        if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
            let alternative = choose_cast_kind(&engine, CastModeKind::Alternative(0));
            engine
                .apply(p1, PlayerAction::ChooseMode(alternative))
                .unwrap();
        }
        aim_at(&mut engine, p1, threatened);
        let mut payments = Vec::new();
        for left in (1..=3).rev() {
            let Pending::ChooseCards {
                player,
                options,
                prompt: ChoicePrompt::CostReturn,
                ..
            } = engine.pending()
            else {
                panic!("expected the next Island payment");
            };
            assert_eq!(*player, p1);
            assert_eq!(options.len(), left);
            assert!(payments.iter().all(|id| !options.contains(id)));
            let object = if payments.is_empty() {
                assert!(options.contains(&other_owned));
                other_owned
            } else {
                options[0]
            };
            payments.push(object);
            engine
                .apply(
                    p1,
                    PlayerAction::ChooseObjects {
                        objects: vec![object],
                    },
                )
                .unwrap();
        }
        let state = engine.state();
        assert!(state.object(spell).unwrap().alt_cast);
        assert!(state.zones.contains(other_owned, ZoneLocation::Hand(p0)));
        assert!(
            payments[1..]
                .iter()
                .all(|&id| state.zones.contains(id, ZoneLocation::Hand(p1)))
        );
        lk::settle(&mut engine);
        assert_eq!(in_graveyard(&engine, p0, bear), Some(threatened));
    }
}
