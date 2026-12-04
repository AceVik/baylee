use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};

#[test]
fn soldevi_sage_sacrifices_two_lands_and_discards_only_from_the_three_cards_drawn() {
    let sage_card = card_index("1f612df3-53b6-4317-9d63-1f903ee3f0c4");
    let mut engine = lk::game(
        SEED,
        &[sage_card, island(), plains(), grizzly_bears()],
        &[island()],
        &[lightning_bolt()],
        &[],
    );
    let sage = lk::obj(&engine, lk::P0, sage_card);
    let island = lk::obj(&engine, lk::P0, island());
    let plains = lk::obj(&engine, lk::P0, plains());
    let old_card = in_hand(&engine, lk::P0, lightning_bolt()).unwrap();
    let library = engine.state().zones.list(ZoneLocation::Library(lk::P0));
    let drawn = library[library.len() - 3..].to_vec();
    let before = library.len();

    kit::activate_object(&mut engine, lk::P0, sage, 0);
    for (chosen, expected) in [(island, &[island, plains][..]), (plains, &[plains][..])] {
        let Pending::ChooseCards {
            options,
            min: 1,
            max: 1,
            prompt: ChoicePrompt::CostSacrifice,
            ..
        } = engine.pending()
        else {
            panic!("expected to choose a land you control");
        };
        assert_eq!(options.len(), expected.len());
        assert!(expected.iter().all(|card| options.contains(card)));
        engine
            .apply(
                lk::P0,
                PlayerAction::ChooseObjects {
                    objects: vec![chosen],
                },
            )
            .unwrap();
    }

    assert!(is_tapped(&engine, sage));
    assert_eq!(lk::zone_of(&engine, island), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, plains), Zone::Graveyard);
    assert_eq!(library_size(&engine, lk::P0), before);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options,
        min: 1,
        max: 1,
        ..
    } = engine.pending()
    else {
        panic!("expected to discard one card drawn by this ability");
    };
    assert_eq!(options.len(), 3);
    assert!(drawn.iter().all(|card| options.contains(card)));
    let discard = |card| PlayerAction::ChooseObjects {
        objects: vec![card],
    };
    assert!(engine.apply(lk::P0, discard(old_card)).is_err());
    engine.apply(lk::P0, discard(drawn[0])).unwrap();
    kit::resolve_the_stack(&mut engine, |_, _| None);

    assert_eq!(lk::zone_of(&engine, old_card), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, drawn[0]), Zone::Graveyard);
    assert_eq!(lk::zone_of(&engine, drawn[1]), Zone::Hand);
    assert_eq!(lk::zone_of(&engine, drawn[2]), Zone::Hand);
    assert_eq!(library_size(&engine, lk::P0), before - 3);
}
