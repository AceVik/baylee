//! `cards/instants/mv_2/redeem_the_lost.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "3c5e269e-1baa-4b40-8e0f-1763ac85dc6b"
fn redeem_the_lost() -> CardIndex {
    card_index("3c5e269e-1baa-4b40-8e0f-1763ac85dc6b")
}

/// Redeem the Lost (`{1}{W}`): targets only a creature you control, grants
/// protection from the chosen color until end of turn, and returns to hand
/// when you win the clash.
#[test]
fn redeem_the_lost_grants_protection_and_returns_to_hand_on_clash_win() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[redeem_the_lost(), index::CRAW_WURM, index::SHOCK],
        &[index::SHOCK],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let wurm = hand_to_library_top(&mut engine, P0, index::CRAW_WURM);
    hand_to_library_top(&mut engine, P1, index::SHOCK);

    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut engine, P0, redeem_the_lost());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![bears],
        "targets only creatures you control (excludes {giant:?})"
    );
    lk::aim(&mut engine, &[bears], &[]);

    // Choose Red for protection, then resolve Clash (MV 6 > MV 1 -> P0 wins).
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
        .expect("choose red protection");
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, true);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, false);
    lk::settle(&mut engine);

    assert!(
        in_hand(&engine, P0, redeem_the_lost()).is_some(),
        "winning clash returns Redeem the Lost to its owner's hand"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(P0)).first(),
        Some(&wurm),
        "P0 chose to put Craw Wurm on the bottom of library"
    );

    // Grizzly Bears has protection from red -> Shock cannot target it.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P0, index::SHOCK);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Shock targets, got {:?}", engine.pending());
    };
    assert!(
        !options.contains(&bears),
        "protection from red prevents red Shock from targeting Grizzly Bears"
    );
    lk::aim(&mut engine, &[], &[P1]);
    lk::settle(&mut engine);
}

/// Redeem the Lost (`{1}{W}`): goes to the graveyard when you lose the clash.
#[test]
fn redeem_the_lost_goes_to_graveyard_on_clash_loss() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[redeem_the_lost(), index::SHOCK],
        &[index::CRAW_WURM],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    hand_to_library_top(&mut engine, P0, index::SHOCK);
    hand_to_library_top(&mut engine, P1, index::CRAW_WURM);

    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut engine, P0, redeem_the_lost());
    lk::aim(&mut engine, &[bears], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, false);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, false);
    lk::settle(&mut engine);

    assert!(
        in_graveyard(&engine, P0, redeem_the_lost()).is_some(),
        "losing clash (1 < 6) leaves Redeem the Lost in the graveyard"
    );
}
