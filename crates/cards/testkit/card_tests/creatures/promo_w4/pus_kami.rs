//! `cards/creatures/promo_w4/pus_kami.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn pus_kami() -> CardIndex {
    card_index("9b2471d4-2821-4220-becc-94bebfdc456f")
}

/// Pus Kami ({5}{B}{B} 3/3 Spirit):
/// "{B}, Sacrifice this creature: Destroy target nonblack creature."
/// "Soulshift 6"
#[test]
fn pus_kami_sacrifices_to_destroy_target_nonblack_creature_only() {
    let mut e = lk::game(
        SEED,
        &[pus_kami()],
        &[grizzly_bears(), scathe_zombies()],
        &[],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, pus_kami());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_zombie = lk::obj(&e, lk::P1, scathe_zombies());
    assert_eq!(pt(&e, kami), (3, 3));

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    activate(&mut e, lk::P0, pus_kami(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected nonblack target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&opp_bear));
    assert!(
        !options.contains(&opp_zombie),
        "cannot target black creatures"
    );
    lk::aim(&mut e, &[opp_bear], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert_eq!(lk::zone_of(&e, kami), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);
}

#[test]
fn pus_kami_soulshift_6_returns_mv_5_spirit_from_graveyard() {
    let mut e = lk::game(
        SEED,
        &[pus_kami(), index::YARGLE_GLUTTON_OF_URBORG],
        &[],
        &[lightning_bolt(), vindicate()],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, pus_kami());
    let yargle = lk::obj(&e, lk::P0, index::YARGLE_GLUTTON_OF_URBORG);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Red, 1),
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[yargle], &[]);
    cast_with_floating(&mut e, lk::P0, vindicate());
    lk::aim(&mut e, &[kami], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&yargle));
    assert!(!options.contains(&kami), "MV 7 exceeds Soulshift 6");
    lk::aim(&mut e, &[yargle], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, yargle), Zone::Hand);
}
