//! `crates/cards/sets/2000/src/inv/barrin_s_spite.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn barrin_s_spite() -> CardIndex {
    card_index("68b038ef-71c4-4ca5-9821-57bf85831bb7")
}

/// Barrin's Spite ({2}{U}{B}) cannot be cast unless one player controls at
/// least two creatures; when resolved, those creatures' controller chooses and
/// sacrifices one and the other returns to its owner's hand.
#[test]
fn barrin_s_spite_enforces_same_controller_sacrifices_chosen_and_bounces_other() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));

    // Boundary: one creature per seat does not satisfy SameController min = 2.
    let mut split = Duel::new(4008, forest())
        .battlefield(
            0,
            &[island(), island(), swamp(), swamp(), index::GRIZZLY_BEARS],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .hand(0, &[barrin_s_spite()])
        .start();
    keep_mulligans(&mut split);
    reach_main_phase(&mut split, p0);
    tap_all_mana(&mut split, p0);
    let spite_split = in_hand(&split, p0, barrin_s_spite()).expect("in hand");
    assert!(
        !priority_offer(&split).castable.contains(&spite_split),
        "two creatures controlled by different players cannot be targeted"
    );

    // P1 controls two creatures while P0 controls one: targets auto-narrow to P1's pair.
    let mut engine = Duel::new(4009, forest())
        .battlefield(
            0,
            &[island(), island(), swamp(), swamp(), index::GRIZZLY_BEARS],
        )
        .battlefield(1, &[index::HILL_GIANT, index::WIND_DRAKE])
        .hand(0, &[barrin_s_spite()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_bear = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).expect("P0 Bear");
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).expect("P1 Giant");
    let drake = on_battlefield(&engine, p1, index::WIND_DRAKE).expect("P1 Drake");

    cast_from_hand(&mut engine, p0, barrin_s_spite());
    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (2, 2));
    assert_eq!(options.len(), 2);
    assert!(options.contains(&giant));
    assert!(options.contains(&drake));
    assert!(!options.contains(&own_bear));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![giant, drake],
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
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(player, p1, "the targeted creatures' controller chooses");
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 2);
    assert!(options.contains(&giant) && options.contains(&drake));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![giant],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(in_graveyard(&engine, p1, index::HILL_GIANT).is_some());
    assert!(on_battlefield(&engine, p1, index::WIND_DRAKE).is_none());
    assert!(in_hand(&engine, p1, index::WIND_DRAKE).is_some());
    assert_eq!(
        on_battlefield(&engine, p0, index::GRIZZLY_BEARS),
        Some(own_bear),
        "untargeted creature stays untouched"
    );
    assert!(in_graveyard(&engine, p0, barrin_s_spite()).is_some());
}
