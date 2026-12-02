//! `cards/sorceries/promo_w3/reduce_to_dreams.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "85bac6ad-b63a-4068-a813-ad685966e171"
fn reduce_to_dreams() -> CardIndex {
    card_index("85bac6ad-b63a-4068-a813-ad685966e171")
}

/// `Reduce to Dreams` (`{3}{U}{U}`): returns all artifacts and enchantments on
/// both battlefields to their owners' hands while leaving nonartifact creatures
/// and lands behind.
#[test]
fn reduce_to_dreams_bounces_all_artifacts_and_enchantments_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                sol_ring(),
                fastbond(),
                index::ORNITHOPTER,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[sol_ring(), fastbond(), index::GRIZZLY_BEARS, plains()])
        .hand(0, &[reduce_to_dreams()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_ring = on_battlefield(&engine, p0, sol_ring()).unwrap();
    let p0_fastbond = on_battlefield(&engine, p0, fastbond()).unwrap();
    let p0_thopter = on_battlefield(&engine, p0, index::ORNITHOPTER).unwrap();
    let p1_ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let p1_fastbond = on_battlefield(&engine, p1, fastbond()).unwrap();

    // Tap only the five Islands so Sol Ring stays untapped and easy to trace.
    tap_mana_where(&mut engine, p0, |id| id != p0_ring);
    cast_with_floating(&mut engine, p0, reduce_to_dreams());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(p0_ring).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(p0_fastbond).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(p0_thopter).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(p1_ring).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(p1_fastbond).unwrap().zone, Zone::Hand);

    assert!(on_battlefield(&engine, p0, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, p1, plains()).is_some());
    assert_eq!(lands_of(&engine, p0).len(), 5);
}
