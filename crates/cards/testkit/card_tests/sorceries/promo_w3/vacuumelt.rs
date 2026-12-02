//! `cards/sorceries/promo_w3/vacuumelt.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;
use baylee_engine::choice::NumberPrompt;

// oracle_id = "eb421a1b-147f-422b-bb8d-483a182a4096"
fn vacuumelt() -> CardIndex {
    card_index("eb421a1b-147f-422b-bb8d-483a182a4096")
}

/// `Vacuumelt` (`{2}{U}`, Replicate `{2}{U}`): when replicated once, creates a
/// copy whose target may be redirected so both targeted creatures bounce; when
/// replicated zero times, bounces only the single target.
#[test]
fn vacuumelt_replicates_with_retargeted_copy_and_bounces_single_at_zero() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Case 1: replicate 1 time ({4}{U}{U}) -> redirect copy to bounce both creatures.
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[island(), island(), island(), island(), island(), island()],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS, index::HILL_GIANT])
        .hand(0, &[vacuumelt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, vacuumelt());
    let Pending::ChooseNumber {
        player,
        min,
        max,
        reason,
    } = engine.pending().clone()
    else {
        panic!(
            "expected Replicate count prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((player, min, max), (p0, 0, 1));
    assert!(matches!(reason, NumberPrompt::Replicate { .. }));

    engine.apply(p0, PlayerAction::ChooseNumber(1)).unwrap();
    aim_at(&mut engine, p0, bears);

    // Both players pass so the replicate trigger resolves and asks for the copy's new target.
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();

    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected copy retarget prompt from Replicate trigger, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((player, min, max), (p0, 0, 1));
    assert!(
        options.contains(&giant) && !options.contains(&bears),
        "Hill Giant is offered as the new target for the copy"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(bears).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(giant).unwrap().zone, Zone::Hand);

    // Case 2: replicate 0 times -> only the single targeted creature bounces.
    let mut once = Duel::new(SEED, island())
        .battlefield(
            0,
            &[island(), island(), island(), island(), island(), island()],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS, index::HILL_GIANT])
        .hand(0, &[vacuumelt()])
        .start();
    keep_mulligans(&mut once);
    reach_main_phase(&mut once, p0);

    let o_bears = on_battlefield(&once, p1, index::GRIZZLY_BEARS).unwrap();
    let o_giant = on_battlefield(&once, p1, index::HILL_GIANT).unwrap();

    tap_all_mana(&mut once, p0);
    cast_with_floating(&mut once, p0, vacuumelt());
    once.apply(p0, PlayerAction::ChooseNumber(0)).unwrap();
    aim_at(&mut once, p0, o_bears);
    pass_until(&mut once, stack_is_empty);

    assert_eq!(once.state().object(o_bears).unwrap().zone, Zone::Hand);
    assert_eq!(
        once.state().object(o_giant).unwrap().zone,
        Zone::Battlefield,
        "unreplicated Vacuumelt bounces only one creature"
    );
}
