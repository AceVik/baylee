//! `cards/instants/mv_2/release_the_ants.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "b420e429-9dec-4993-a45f-3458795e5cbe"
fn release_the_ants() -> CardIndex {
    card_index("b420e429-9dec-4993-a45f-3458795e5cbe")
}

/// Release the Ants (`{1}{R}`): deals 1 damage to any target, returns to hand
/// when you win the clash, and goes to the graveyard when you lose the clash.
#[test]
fn release_the_ants_deals_one_damage_and_bounces_only_on_clash_win() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[release_the_ants(), index::SHOCK, index::CRAW_WURM],
        &[index::SERRA_ANGEL],
    );
    // P0 library top-down: Craw Wurm (MV 6), Shock (MV 1).
    // P1 library top: Serra Angel (MV 5).
    hand_to_library_top(&mut engine, P0, index::SHOCK);
    hand_to_library_top(&mut engine, P0, index::CRAW_WURM);
    hand_to_library_top(&mut engine, P1, index::SERRA_ANGEL);

    // Cast #1: 1 dmg to P1; clash 6 vs 5 -> P0 wins, bottoms Craw Wurm, keeps Ants.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut engine, P0, release_the_ants());
    lk::aim(&mut engine, &[], &[P1]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, true);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, false);
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, P1), 19);
    assert!(
        in_hand(&engine, P0, release_the_ants()).is_some(),
        "winning clash returns Release the Ants to hand"
    );

    // Cast #2: 1 dmg to P1; clash 1 vs 5 -> P0 loses, Ants goes to graveyard.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut engine, P0, release_the_ants());
    lk::aim(&mut engine, &[], &[P1]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, false);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    lk::yes_no(&mut engine, false);
    lk::settle(&mut engine);

    assert_eq!(lk::life(&engine, P1), 18);
    assert!(
        in_graveyard(&engine, P0, release_the_ants()).is_some(),
        "losing clash puts Release the Ants into the graveyard"
    );
}
