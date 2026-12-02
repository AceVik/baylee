//! `crates/cards/sets/1999/src/uds/rofellos_s_gift.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn rofellos_s_gift() -> CardIndex {
    card_index("7c309759-e607-4bad-b615-f7c673e508ac")
}

/// Rofellos's Gift ({G}) lets you reveal any number of green cards in your
/// hand (excluding colorless lands) and returns that many enchantment cards
/// from your graveyard to your hand.
#[test]
fn rofellos_s_gift_reveals_green_cards_and_returns_that_many_enchantments() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4033, forest())
        .battlefield(0, &[forest()])
        .hand(
            0,
            &[
                rofellos_s_gift(),
                index::GRIZZLY_BEARS,
                wild_elephant(),
                plains(),
                forest(),
                rancor(),
                sterling_grove(),
                fastbond(),
                index::HILL_GIANT,
            ],
        )
        .hand(1, &[rancor()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_rancor = hand_to_graveyard(&mut engine, p0, rancor());
    let gy_grove = hand_to_graveyard(&mut engine, p0, sterling_grove());
    let gy_fastbond = hand_to_graveyard(&mut engine, p0, fastbond());
    let gy_giant = hand_to_graveyard(&mut engine, p0, index::HILL_GIANT);
    let p1_gy_rancor = hand_to_graveyard(&mut engine, p1, rancor());

    let hand_bears = in_hand(&engine, p0, index::GRIZZLY_BEARS).expect("Bears in hand");
    let hand_elephant = in_hand(&engine, p0, wild_elephant()).expect("Elephant in hand");
    let hand_plains = in_hand(&engine, p0, plains()).expect("Plains in hand");
    let hand_forest = in_hand(&engine, p0, forest()).expect("Forest in hand");

    cast_from_hand(&mut engine, p0, rofellos_s_gift());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("stopped on reveal ChooseCards")
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (0, 2));
    assert_eq!(options.len(), 2);
    assert!(options.contains(&hand_bears));
    assert!(options.contains(&hand_elephant));
    assert!(
        !options.contains(&hand_plains) && !options.contains(&hand_forest),
        "lands are colorless and cannot be revealed as green cards"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![hand_bears, hand_elephant],
            },
        )
        .unwrap();

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected graveyard enchantment choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(prompt, ChoicePrompt::FromGraveyard);
    assert_eq!((min, max), (2, 2));
    assert_eq!(options.len(), 3);
    assert!(options.contains(&gy_rancor));
    assert!(options.contains(&gy_grove));
    assert!(options.contains(&gy_fastbond));
    assert!(!options.contains(&gy_giant), "non-enchantment excluded");
    assert!(
        !options.contains(&p1_gy_rancor),
        "opponent's graveyard enchantment excluded"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![gy_rancor, gy_grove],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(in_hand(&engine, p0, rancor()), Some(gy_rancor));
    assert_eq!(in_hand(&engine, p0, sterling_grove()), Some(gy_grove));
    assert_eq!(in_graveyard(&engine, p0, fastbond()), Some(gy_fastbond));
    assert_eq!(in_graveyard(&engine, p0, index::HILL_GIANT), Some(gy_giant));
    assert_eq!(in_graveyard(&engine, p1, rancor()), Some(p1_gy_rancor));
    assert!(in_graveyard(&engine, p0, rofellos_s_gift()).is_some());
}

/// Revealing zero green cards returns zero enchantment cards.
#[test]
fn rofellos_s_gift_revealing_zero_green_cards_returns_nothing() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(4034, forest())
        .battlefield(0, &[forest()])
        .hand(0, &[rofellos_s_gift(), index::GRIZZLY_BEARS, rancor()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_rancor = hand_to_graveyard(&mut engine, p0, rancor());
    cast_from_hand(&mut engine, p0, rofellos_s_gift());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(in_graveyard(&engine, p0, rancor()), Some(gy_rancor));
    assert!(in_hand(&engine, p0, rancor()).is_none());
}
