//! `cards/sorceries/promo_w4/macabre_waltz.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "cf75dbd8-b65a-48d9-b96b-4afb43f336d1"
fn macabre_waltz() -> CardIndex {
    card_index("cf75dbd8-b65a-48d9-b96b-4afb43f336d1")
}

/// `Macabre Waltz` (`{1}{B}`): returns up to two target creature cards from
/// your graveyard to your hand (excluding noncreatures), then discards a card.
#[test]
fn macabre_waltz_returns_up_to_two_creatures_then_discards_one() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp()])
        .hand(
            0,
            &[
                macabre_waltz(),
                plains(),
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::SAVANNAH_LIONS,
                sol_ring(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_plains = in_hand(&engine, p0, plains()).unwrap();
    let bears = hand_to_graveyard(&mut engine, p0, index::GRIZZLY_BEARS);
    let giant = hand_to_graveyard(&mut engine, p0, index::HILL_GIANT);
    let lions = hand_to_graveyard(&mut engine, p0, index::SAVANNAH_LIONS);
    let ring = hand_to_graveyard(&mut engine, p0, sol_ring());

    cast_from_hand(&mut engine, p0, macabre_waltz());
    let Pending::ChooseTargets {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected creature targets, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 2));
    assert!(options.contains(&bears) && options.contains(&giant) && options.contains(&lions));
    assert!(
        !options.contains(&ring),
        "noncreature Sol Ring cannot be targeted by Macabre Waltz"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, giant],
                players: vec![],
            },
        )
        .unwrap();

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
        panic!("expected discard prompt, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max), (p0, 1, 1));
    assert!(
        options.contains(&bears) && options.contains(&giant) && options.contains(&p0_plains),
        "returned creatures are already in hand when choosing what to discard"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_plains],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(bears).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(giant).unwrap().zone, Zone::Hand);
    assert_eq!(
        engine.state().object(p0_plains).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(engine.state().object(lions).unwrap().zone, Zone::Graveyard);
}
