use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

#[test]
fn reinforcements_puts_up_to_three_legal_targets_in_the_owners_order() {
    let reinforcements = card_index("ff27ff96-afd2-45df-b799-3046179e27c6");
    for remove_one in [false, true] {
        let mut engine = lk::game(
            SEED,
            &[plains(); 2],
            &[swamp()],
            &[
                reinforcements,
                reinforcements,
                grizzly_bears(),
                llanowar_elves(),
                wild_elephant(),
                plains(),
            ],
            &[index::CLING_TO_DUST, grizzly_bears()],
        );
        let bears = hand_to_graveyard(&mut engine, lk::P0, grizzly_bears());
        let elves = hand_to_graveyard(&mut engine, lk::P0, llanowar_elves());
        let elephant = hand_to_graveyard(&mut engine, lk::P0, wild_elephant());
        let land = hand_to_graveyard(&mut engine, lk::P0, plains());
        let opposing = hand_to_graveyard(&mut engine, lk::P1, grizzly_bears());
        let before = library_size(&engine, lk::P0);

        cast_from_hand(&mut engine, lk::P0, reinforcements);
        let Pending::ChooseTargets {
            options,
            min: 0,
            max: 3,
            ..
        } = engine.pending()
        else {
            panic!("expected a choice of up to three graveyard targets");
        };
        assert_eq!(options.len(), 3);
        assert!(
            [bears, elves, elephant]
                .iter()
                .all(|card| options.contains(card))
        );
        lk::aim(&mut engine, &[bears, elves, elephant], &[]);

        if remove_one {
            engine.apply(lk::P0, PlayerAction::PassPriority).unwrap();
            cast_from_hand(&mut engine, lk::P1, index::CLING_TO_DUST);
            aim_at(&mut engine, lk::P1, elves);
        }
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::Arrange { .. })
        });
        let order = if remove_one {
            assert_eq!(lk::zone_of(&engine, elves), Zone::Exile);
            vec![elephant, bears]
        } else {
            vec![elephant, elves, bears]
        };
        let Pending::Arrange {
            player,
            cards,
            piles,
            prompt: ArrangePrompt::Order,
        } = engine.pending()
        else {
            panic!("expected the owner to order the selected cards");
        };
        assert_eq!(*player, lk::P0);
        assert_eq!(cards.len(), order.len());
        assert!(order.iter().all(|card| cards.contains(card)));
        assert_eq!(piles[0].place, ArrangePlace::LibraryTop);
        engine
            .apply(
                lk::P0,
                PlayerAction::Arrange {
                    piles: vec![order.clone()],
                },
            )
            .unwrap();
        kit::resolve_the_stack(&mut engine, |_, _| None);
        let library = engine.state().zones.list(ZoneLocation::Library(lk::P0));
        assert_eq!(library.len(), before + order.len());
        assert!(library.iter().rev().take(order.len()).copied().eq(order));
        assert_eq!(lk::zone_of(&engine, land), Zone::Graveyard);
        assert_eq!(lk::zone_of(&engine, opposing), Zone::Graveyard);
    }
}
