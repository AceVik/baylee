//! `cards/1996/src/all/browse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn browse() -> CardIndex {
    card_index("49491601-e272-4603-9348-185a2953bd4b")
}

/// `Browse` ({2}{U}{U}, Enchantment):
/// `{2}{U}{U}: Look at the top five cards of your library, put one of them into
/// your hand, and exile the rest.`
#[test]
fn browse_looks_at_top_five_keeps_one_in_hand_and_exiles_four() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[browse(), island(), island(), island(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_before = library_size(&engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, browse(), 0);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );

    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(options.len(), 5);
    assert_eq!((min, max), (1, 1));
    let kept = options[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![kept],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 5);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Hand(p0))
            .contains(&kept)
    );
    let exile = engine.state().zones.list(ZoneLocation::Exile(p0));
    assert_eq!(exile.len(), 4);
    for id in &options[1..] {
        assert!(exile.contains(id));
    }
}
