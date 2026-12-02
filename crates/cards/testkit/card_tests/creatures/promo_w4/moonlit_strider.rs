//! `cards/creatures/promo_w4/moonlit_strider.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn moonlit_strider() -> CardIndex {
    card_index("8524a6a9-4d4c-4796-aad3-0f08f825a239")
}

/// Moonlit Strider ({3}{W} 1/4 Spirit):
/// "Sacrifice this creature: Target creature you control gains protection from
/// the color of your choice until end of turn."
/// "Soulshift 3"
#[test]
fn moonlit_strider_sacrifices_to_grant_protection_from_chosen_color() {
    let mut e = lk::game(
        SEED,
        &[moonlit_strider(), grizzly_bears()],
        &[grizzly_bears()],
        &[lightning_bolt()],
        &[],
    );
    let strider = lk::obj(&e, lk::P0, moonlit_strider());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, strider), (1, 4));

    // Ability 1: SacrificeSelf -> target creature you control -> ChooseColor(Red).
    activate(&mut e, lk::P0, moonlit_strider(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!(
            "expected creature you control target, got {:?}",
            e.pending()
        );
    };
    assert!(options.contains(&my_bear));
    assert!(!options.contains(&opp_bear), "only creatures you control");
    lk::aim(&mut e, &[my_bear], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, strider), Zone::Graveyard);

    // Protection from red stops Lightning Bolt from targeting Grizzly Bears.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Bolt target options, got {:?}", e.pending());
    };
    assert!(
        !options.contains(&my_bear),
        "protection from red makes my_bear an illegal target for Lightning Bolt"
    );
    assert!(options.contains(&opp_bear));
    lk::aim(&mut e, &[opp_bear], &[]);
    lk::settle(&mut e);
}

#[test]
fn moonlit_strider_soulshift_3_returns_mv_2_spirit_from_graveyard() {
    let mut e = lk::game(
        SEED,
        &[moonlit_strider(), index::MURMURING_PHANTASM],
        &[],
        &[vindicate(), vindicate()],
        &[],
    );
    let strider = lk::obj(&e, lk::P0, moonlit_strider());
    let phantasm = lk::obj(&e, lk::P0, index::MURMURING_PHANTASM);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[phantasm], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 1),
            (ManaColor::White, 1),
            (ManaColor::Black, 1),
        ],
    );
    cast_with_floating(&mut e, lk::P0, vindicate());
    lk::aim(&mut e, &[strider], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(
        options.contains(&phantasm),
        "MV 2 Spirit matches Soulshift 3"
    );
    assert!(!options.contains(&strider), "MV 4 exceeds Soulshift 3");
    lk::aim(&mut e, &[phantasm], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, phantasm), Zone::Hand);
}
