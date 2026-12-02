//! `cards/artifacts/mv_2/wurmwall_sweeper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn wurmwall_sweeper() -> CardIndex {
    card_index("320ed2ec-ef06-41fb-ac8a-72579f11544c")
}

/// Wurmwall Sweeper (320ed2ec-ef06-41fb-ac8a-72579f11544c) — {2} Artifact — Spacecraft (2/2):
/// "When this Spacecraft enters, surveil 2."
/// "Station"
/// "4+ | Flying"
#[test]
fn wurmwall_sweeper_surveils_two_on_etb_and_stations_into_two_two_flyer_at_four_plus() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), hill_giant(), gray_ogre()])
        .hand(0, &[wurmwall_sweeper()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, hill_giant()).unwrap();
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let gy_before = engine.state().zones.list(ZoneLocation::Graveyard(p0)).len();

    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, wurmwall_sweeper());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Arrange { .. }) || stack_is_empty(e)
    });
    let Pending::Arrange { cards, piles, .. } = engine.pending().clone() else {
        panic!(
            "expected surveil Arrange prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(cards.len(), 2, "surveil 2 inspects top two cards");
    let chosen_piles = if piles[0].place == ArrangePlace::Graveyard {
        vec![vec![cards[0]], vec![cards[1]]]
    } else {
        vec![vec![cards[1]], vec![cards[0]]]
    };
    engine
        .apply(
            p0,
            PlayerAction::Arrange {
                piles: chosen_piles,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        gy_before + 1
    );

    let sweeper = on_battlefield(&engine, p0, wurmwall_sweeper()).unwrap();
    // 3 counters from Hill Giant (< 4+): still not a creature.
    activate(&mut engine, p0, wurmwall_sweeper(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        !engine
            .state()
            .object(sweeper)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE)
    );

    // +2 counters from Gray Ogre -> 5 (>= 4+): becomes 2/2 flying artifact creature!
    activate(&mut engine, p0, wurmwall_sweeper(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ogre],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, sweeper, CounterKind::Charge), 5);
    assert_eq!(pt(&engine, sweeper), (2, 2));
    assert!(keywords(&engine, sweeper).contains(KeywordSet::FLYING));
}
