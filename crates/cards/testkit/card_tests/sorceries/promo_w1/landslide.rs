//! `crates/cards/sets/1999/src/uds/landslide.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn landslide() -> CardIndex {
    card_index("f15761cf-2ac5-4458-957c-15badb1dda50")
}

/// Landslide ({R}) lets the caster sacrifice any number of Mountains they
/// control (ignoring non-Mountain lands and opponent's Mountains) and deals
/// that much damage to target player or planeswalker (never a creature).
#[test]
fn landslide_sacrifices_chosen_mountains_and_deals_that_much_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4017, forest())
        .battlefield(0, &[mountain(), mountain(), mountain(), plains()])
        .battlefield(1, &[mountain(), index::GRIZZLY_BEARS])
        .hand(0, &[landslide()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_mountains = all_on_battlefield(&engine, p0, mountain());
    let p0_plains = on_battlefield(&engine, p0, plains()).expect("P0 Plains");
    let p1_mountain = on_battlefield(&engine, p1, mountain()).expect("P1 Mountain");
    let p1_bear = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).expect("P1 Bear");

    cast_from_hand(&mut engine, p0, landslide());
    let Pending::ChooseTargets {
        player,
        options,
        player_options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert!(
        !options.contains(&p1_bear),
        "creatures are not legal targets for Landslide"
    );
    assert!(player_options.contains(&p1));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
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
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (0, 3));
    assert_eq!(options.len(), 3);
    assert!(!options.contains(&p0_plains), "Plains is not a Mountain");
    assert!(
        !options.contains(&p1_mountain),
        "opponent's Mountain cannot be sacrificed"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_mountains[0], p0_mountains[1]],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(
        life_of(&engine, p1),
        18,
        "2 damage for 2 sacrificed Mountains"
    );
    assert_eq!(
        all_on_battlefield(&engine, p0, mountain()),
        vec![p0_mountains[2]]
    );
    assert_eq!(on_battlefield(&engine, p0, plains()), Some(p0_plains));
    assert_eq!(on_battlefield(&engine, p1, mountain()), Some(p1_mountain));
    assert!(in_graveyard(&engine, p0, landslide()).is_some());
}

/// Choosing to sacrifice zero Mountains leaves every land intact and deals
/// zero damage.
#[test]
fn landslide_sacrificing_zero_mountains_deals_zero_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4018, forest())
        .battlefield(0, &[mountain(), mountain()])
        .hand(0, &[landslide()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, landslide());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(life_of(&engine, p1), 20);
    assert_eq!(all_on_battlefield(&engine, p0, mountain()).len(), 2);
}
