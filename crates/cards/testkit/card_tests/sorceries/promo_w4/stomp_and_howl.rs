//! `cards/sorceries/promo_w4/stomp_and_howl.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "7cc809ed-5ce1-40d1-896d-014ca8e2b5a6"
fn stomp_and_howl() -> CardIndex {
    card_index("7cc809ed-5ce1-40d1-896d-014ca8e2b5a6")
}

/// `Stomp and Howl` (`{2}{G}`): requires both a target artifact and a target
/// enchantment to cast, and destroys both on resolution while sparing other
/// permanents.
#[test]
fn stomp_and_howl_requires_both_targets_and_destroys_artifact_and_enchantment() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);

    // Without an enchantment on the battlefield, Stomp and Howl cannot be cast.
    let mut missing = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest()])
        .battlefield(1, &[sol_ring()])
        .hand(0, &[stomp_and_howl()])
        .start();
    keep_mulligans(&mut missing);
    reach_main_phase(&mut missing, p0);
    tap_all_mana(&mut missing, p0);
    let spell_missing = in_hand(&missing, p0, stomp_and_howl()).unwrap();
    assert!(
        !priority_offer(&missing).castable.contains(&spell_missing),
        "cannot cast Stomp and Howl without a legal enchantment target"
    );

    // With both an artifact and an enchantment, targets and destroys both.
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest()])
        .battlefield(1, &[sol_ring(), fastbond(), index::GRIZZLY_BEARS])
        .hand(0, &[stomp_and_howl()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let fb = on_battlefield(&engine, p1, fastbond()).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, stomp_and_howl());
    let first_opts = aim_at(&mut engine, p0, ring);
    assert!(
        first_opts.contains(&ring) && !first_opts.contains(&fb) && !first_opts.contains(&bears)
    );
    let second_opts = aim_at(&mut engine, p0, fb);
    assert!(
        second_opts.contains(&fb) && !second_opts.contains(&ring) && !second_opts.contains(&bears)
    );

    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
    assert!(in_graveyard(&engine, p1, fastbond()).is_some());
    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_some());
}
