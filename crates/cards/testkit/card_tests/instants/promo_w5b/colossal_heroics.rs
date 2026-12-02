//! `Colossal Heroics` — `{2}{G}` instant with strive `{1}{G}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn colossal_heroics() -> CardIndex {
    card_index("5b01acaf-bcf4-4ac1-ac62-2f25a45c2589")
}

/// Oracle: "Strive — This spell costs {1}{G} more to cast for each target beyond the first.
/// Any number of target creatures each get +2/+2 until end of turn. Untap those creatures."
#[test]
fn colossal_heroics_pumps_and_untaps_multiple_attacked_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[colossal_heroics()])
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::LLANOWAR_ELVES,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();
    let elves = on_battlefield(&engine, p0, index::LLANOWAR_ELVES).unwrap();

    partials_w1b_kit::declare_attack(&mut engine, &[bears, giant], p1);
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });
    assert!(is_tapped(&engine, bears) && is_tapped(&engine, giant));

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, colossal_heroics());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(!is_tapped(&engine, bears));
    assert!(!is_tapped(&engine, giant));
    assert_eq!(pt(&engine, bears), (4, 4));
    assert_eq!(pt(&engine, giant), (5, 5));
    assert_eq!(pt(&engine, elves), (1, 1));

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, giant), (3, 3));
}
