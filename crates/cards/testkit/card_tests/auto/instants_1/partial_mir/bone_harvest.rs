use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

#[test]
fn bone_harvest_orders_multiple_cards_and_draws_even_when_cast_without_targets() {
    let harvest = card_index("0cc38d20-5ae8-413a-9f26-ff13cd92f24c");
    for choose_targets in [false, true] {
        let mut engine = lk::game(
            SEED,
            &[swamp(); 3],
            &[],
            &[harvest, grizzly_bears(), wild_elephant()],
            &[],
        );
        let bears = hand_to_graveyard(&mut engine, lk::P0, grizzly_bears());
        let elephant = hand_to_graveyard(&mut engine, lk::P0, wild_elephant());
        let old_top = *engine
            .state()
            .zones
            .list(ZoneLocation::Library(lk::P0))
            .last()
            .unwrap();
        let hand_before = engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len();

        cast_from_hand(&mut engine, lk::P0, harvest);
        let draw = if choose_targets {
            lk::aim(&mut engine, &[bears, elephant], &[]);
            pass_until(&mut engine, |e| {
                matches!(e.pending(), Pending::Arrange { .. })
            });
            let Pending::Arrange {
                player,
                cards,
                piles,
                ..
            } = engine.pending()
            else {
                unreachable!("waited for the arrangement");
            };
            assert_eq!(*player, lk::P0);
            assert_eq!(cards.len(), 2);
            assert!(cards.contains(&bears) && cards.contains(&elephant));
            assert_eq!(piles[0].place, ArrangePlace::LibraryTop);
            engine
                .apply(
                    lk::P0,
                    PlayerAction::Arrange {
                        piles: vec![vec![elephant, bears]],
                    },
                )
                .unwrap();
            elephant
        } else {
            lk::aim(&mut engine, &[], &[]);
            old_top
        };
        kit::resolve_the_stack(&mut engine, |_, _| None);
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
            hand_before - 1
        );
        assert_eq!(
            engine
                .state()
                .zones
                .list(ZoneLocation::Library(lk::P0))
                .last(),
            Some(&draw)
        );

        reach_their_main_phase(&mut engine, lk::P1);
        assert_eq!(lk::zone_of(&engine, draw), Zone::Hand);
        assert_eq!(
            lk::zone_of(&engine, bears),
            if choose_targets {
                Zone::Library
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Hand(lk::P0)).len(),
            hand_before
        );
    }
}
