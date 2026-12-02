//! `Cruel Feeding` — `{B}` instant with strive `{2}{B}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cruel_feeding() -> CardIndex {
    card_index("ef60bb5b-7cf5-4b4d-a725-4531fc0c852a")
}

/// Oracle: "Strive — This spell costs {2}{B} more to cast for each target beyond the first.
/// Any number of target creatures each get +1/+0 and gain lifelink until end of turn."
#[test]
fn cruel_feeding_strives_grants_power_and_lifelink_in_combat_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[cruel_feeding()])
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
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
    cast_with_floating(&mut engine, p0, cruel_feeding());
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

    assert_eq!(pt(&engine, bears), (3, 2));
    assert!(keywords(&engine, bears).contains(KeywordSet::LIFELINK));
    assert_eq!(pt(&engine, vanguard), (3, 1));
    assert!(keywords(&engine, vanguard).contains(KeywordSet::LIFELINK));

    partials_w1b_kit::declare_attack(&mut engine, &[bears, vanguard], p1);
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);

    assert_eq!(life_of(&engine, p1), 14);
    assert_eq!(life_of(&engine, p0), 26);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::LIFELINK));
}
