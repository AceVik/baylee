use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

#[test]
fn dream_cache_returns_two_cards_together_to_the_chosen_end_of_the_library() {
    let dream = card_index("81338d64-8fc3-41ac-afc8-e2a79df1159b");
    let caster = lk::P0;
    for bottom in [false, true] {
        let mut engine = lk::game(SEED, &[island(); 3], &[], &[dream, lightning_bolt()], &[]);
        let old_hand_card = in_hand(&engine, caster, lightning_bolt()).unwrap();
        let library = engine.state().zones.list(ZoneLocation::Library(caster));
        let before = library.len();
        let drawn = library[before - 1];
        let unchosen_top = library[before - 4];
        let unchosen_bottom = library[0];
        cast_from_hand(&mut engine, caster, dream);
        pass_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseCastMode { .. })
        });
        let Pending::ChooseCastMode {
            player, options, ..
        } = engine.pending()
        else {
            unreachable!("waited for the top or bottom choice");
        };
        assert_eq!((*player, options.len()), (caster, 2));
        assert_eq!(
            engine.state().zones.list(ZoneLocation::Hand(caster)).len(),
            4
        );
        engine
            .apply(caster, PlayerAction::ChooseMode(usize::from(bottom)))
            .unwrap();

        let Pending::ChooseCards {
            player,
            options,
            min: 2,
            max: 2,
            ..
        } = engine.pending()
        else {
            panic!("expected to return exactly two cards from hand");
        };
        assert_eq!(*player, caster);
        assert!(options.contains(&old_hand_card) && options.contains(&drawn));
        engine
            .apply(
                caster,
                PlayerAction::ChooseObjects {
                    objects: vec![old_hand_card, drawn],
                },
            )
            .unwrap();
        if bottom {
            let Pending::Arrange { player, piles, .. } = engine.pending() else {
                panic!("expected to order the two cards on the bottom");
            };
            assert_eq!(*player, caster);
            assert_eq!(piles[0].place, ArrangePlace::LibraryBottom);
            engine
                .apply(
                    caster,
                    PlayerAction::Arrange {
                        piles: vec![vec![old_hand_card, drawn]],
                    },
                )
                .unwrap();
        }
        kit::resolve_the_stack(&mut engine, |_, _| None);
        let library = engine.state().zones.list(ZoneLocation::Library(caster));
        assert_eq!(library.len(), before - 1);
        if bottom {
            assert_eq!(&library[..2], &[drawn, old_hand_card]);
            assert_eq!(library.last(), Some(&unchosen_top));
        } else {
            assert_eq!(&library[library.len() - 2..], &[old_hand_card, drawn]);
            assert_eq!(library[0], unchosen_bottom);
        }
    }
}
