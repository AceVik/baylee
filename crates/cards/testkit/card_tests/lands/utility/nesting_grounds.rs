//! `cards/lands/utility/nesting_grounds.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

/// Nesting Grounds: "{T}: Add {C}." / "{1}, {T}: Move a counter from target permanent you control onto a second target permanent. Activate only as a sorcery."
/// Activating ability 0 adds one colorless mana to the pool and taps the land.
#[test]
fn nesting_grounds_taps_for_colorless_mana() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(133, forest())
        .battlefield(0, &[nesting_grounds()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let land = on_battlefield(&engine, p0, nesting_grounds()).expect("Nesting Grounds deployed");
    activate(&mut engine, p0, nesting_grounds(), 0);

    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(pool.available(ManaColor::Colorless), 1);
    assert!(is_tapped(&engine, land));
}

/// "{1}, {T}: Move a counter from target permanent you control onto a second
/// target permanent. Activate only as a sorcery." With a counter to move and
/// the {1} floating, the move is on offer in the own main phase and in
/// neither the stack-holding window nor the opponent's turn.
#[test]
fn nesting_grounds_counter_move_is_sorcery_timing_only() {
    use baylee_card_testkit::card_tests::legends_kit as kit;
    use baylee_core::generated::index;
    let mut e = kit::game(
        951,
        &[nesting_grounds(), index::GRIZZLY_BEARS, index::SOL_RING],
        &[],
        &[llanowar_elves()],
        &[],
    );
    let grounds = kit::obj(&e, kit::P0, nesting_grounds());
    let bear = kit::obj(&e, kit::P0, index::GRIZZLY_BEARS);
    baylee_engine::replacement::put_counters(
        e.dev_state_mut(kit::P0).unwrap(),
        bear,
        CounterKind::Charge,
        1,
    );
    assert_sorcery_timing_only(&mut e, grounds, 1, &[(ManaColor::Colorless, 1)]);
}

#[test]
fn nesting_grounds_needs_a_different_destination() {
    use baylee_card_testkit::card_tests::legends_kit as kit;
    use baylee_core::generated::index;
    for revision in [8, baylee_core::preset::RULES_REVISION] {
        let mut e = kit::game_at(
            revision,
            952,
            &[nesting_grounds(), index::GRIZZLY_BEARS],
            &[],
            &[],
            &[],
        );
        let bear = kit::obj(&e, kit::P0, index::GRIZZLY_BEARS);
        let land = kit::obj(&e, kit::P0, nesting_grounds());
        baylee_engine::replacement::put_counters(
            e.dev_state_mut(kit::P0).unwrap(),
            bear,
            CounterKind::Charge,
            1,
        );
        kit::float(&mut e, kit::P0, &[(ManaColor::Colorless, 1)]);
        activate(&mut e, kit::P0, nesting_grounds(), 1);
        kit::aim(&mut e, &[bear], &[]);
        let Pending::ChooseTargets { options, .. } = e.pending() else {
            panic!("expected a second target, got {:?}", e.pending());
        };
        assert_eq!(options.contains(&bear), revision == 8);
        assert!(options.contains(&land));
        kit::aim(&mut e, &[land], &[]);
        kit::settle(&mut e);
        assert_eq!(
            e.state
                .object(land)
                .unwrap()
                .counters
                .get(CounterKind::Charge),
            1
        );
    }
}
