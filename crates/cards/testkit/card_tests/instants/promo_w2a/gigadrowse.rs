//! `cards/2006/src/gpt/gigadrowse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "9cc64a91-82d2-4be1-812f-531863e99801"
fn gigadrowse() -> CardIndex {
    card_index("9cc64a91-82d2-4be1-812f-531863e99801")
}

/// Gigadrowse ({U}, Replicate {U}): taps target permanent and, when replicated
/// twice, puts two retargetable copies on the stack to tap three permanents.
#[test]
fn gigadrowse_replicates_to_tap_multiple_permanents() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT, index::SOL_RING],
        &[gigadrowse()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let ring = lk::obj(&engine, P1, index::SOL_RING);

    // Float {U}{U}{U}: pay base {U} plus two replicates of {U}.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    cast_replicated(&mut engine, P0, gigadrowse(), 2);
    lk::aim(&mut engine, &[bears], &[]);

    // Both pass so the replicate trigger resolves and asks retargeting for each copy.
    engine.apply(P0, PlayerAction::PassPriority).unwrap();
    engine.apply(P1, PlayerAction::PassPriority).unwrap();
    lk::aim(&mut engine, &[giant], &[]);
    lk::aim(&mut engine, &[ring], &[]);
    lk::settle(&mut engine);

    assert_eq!(lk::pool_total(&engine, P0), 0);
    assert!(is_tapped(&engine, bears), "original tapped Grizzly Bears");
    assert!(is_tapped(&engine, giant), "copy 1 tapped Hill Giant");
    assert!(is_tapped(&engine, ring), "copy 2 tapped Sol Ring");
}

/// Casting Gigadrowse without extra mana skips replicate and taps one target.
#[test]
fn gigadrowse_unreplicated_taps_one_permanent() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[gigadrowse()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    lk::cast_at(&mut engine, P0, gigadrowse(), &[bears], &[]);

    assert!(is_tapped(&engine, bears));
    assert!(!is_tapped(&engine, giant));
}
