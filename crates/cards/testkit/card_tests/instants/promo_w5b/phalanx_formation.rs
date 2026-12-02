//! `Phalanx Formation` — `{2}{W}` instant with strive `{1}{W}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn phalanx_formation() -> CardIndex {
    card_index("799e7bb4-b03c-4568-b321-7810868bdcd7")
}

/// Oracle: "Strive — This spell costs {1}{W} more to cast for each target beyond the first.
/// Any number of target creatures each gain double strike until end of turn."
#[test]
fn phalanx_formation_grants_double_strike_to_striven_targets_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[phalanx_formation()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, phalanx_formation());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, vanguard],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, bears).contains(KeywordSet::DOUBLE_STRIKE));
    assert!(keywords(&engine, vanguard).contains(KeywordSet::DOUBLE_STRIKE));

    partials_w1b_kit::declare_attack(&mut engine, &[bears, vanguard], p1);
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(
        life_of(&engine, p1),
        12,
        "2*2 + 2*2 = 8 double-strike damage"
    );

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert!(!keywords(&engine, bears).contains(KeywordSet::DOUBLE_STRIKE));
    assert!(!keywords(&engine, vanguard).contains(KeywordSet::DOUBLE_STRIKE));
}
