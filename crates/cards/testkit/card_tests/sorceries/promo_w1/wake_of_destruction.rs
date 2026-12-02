//! `crates/cards/sets/1999/src/uds/wake_of_destruction.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn wake_of_destruction() -> CardIndex {
    card_index("562f7f99-ee67-4a14-b5e2-1a4ae710726d")
}

/// Wake of Destruction ({3}{R}{R}{R}) destroys the targeted land and every
/// other land with the same name under any player's control, while sparing
/// lands with different names and nonland permanents.
#[test]
fn wake_of_destruction_destroys_target_land_and_all_other_lands_sharing_its_name() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4046, forest())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                plains(),
            ],
        )
        .battlefield(1, &[plains(), plains(), island(), sol_ring()])
        .hand(0, &[wake_of_destruction()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = all_on_battlefield(&engine, p1, plains());
    assert_eq!(p1_plains.len(), 2);
    let p1_island = on_battlefield(&engine, p1, island()).expect("P1 Island");
    let p1_ring = on_battlefield(&engine, p1, sol_ring()).expect("P1 Sol Ring");

    cast_from_hand(&mut engine, p0, wake_of_destruction());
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
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&p1_plains[0]));
    assert!(!options.contains(&p1_ring), "only lands may be targeted");

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_plains[0]],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(
        all_on_battlefield(&engine, p1, plains()).is_empty(),
        "both opposing Plains are destroyed"
    );
    assert!(
        all_on_battlefield(&engine, p0, plains()).is_empty(),
        "caster's own Plains sharing the name is also destroyed"
    );
    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        2
    );
    assert_eq!(
        on_battlefield(&engine, p1, island()),
        Some(p1_island),
        "differently named land survives"
    );
    assert_eq!(
        all_on_battlefield(&engine, p0, mountain()).len(),
        6,
        "caster's Mountains survive"
    );
    assert_eq!(on_battlefield(&engine, p1, sol_ring()), Some(p1_ring));
    assert!(in_graveyard(&engine, p0, wake_of_destruction()).is_some());
}
