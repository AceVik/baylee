//! `cards/creatures/promo_w4/harbinger_of_spring.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn harbinger_of_spring() -> CardIndex {
    card_index("11c2e14c-cee5-480d-b1be-a6b7e245332a")
}

/// Harbinger of Spring ({4}{G} 2/1 Spirit):
/// "Protection from non-Spirit creatures"
/// "Soulshift 4 (When this creature dies, you may return target Spirit card
/// with mana value 4 or less from your graveyard to your hand.)"
#[test]
fn harbinger_of_spring_has_protection_from_non_spirits_and_soulshift_4() {
    let mut e = lk::game(
        SEED,
        &[
            harbinger_of_spring(),
            index::MURMURING_PHANTASM,
            index::YARGLE_GLUTTON_OF_URBORG,
        ],
        &[grizzly_bears(), index::GEIST_OF_THE_MOORS],
        &[vindicate(), lightning_bolt()],
        &[],
    );
    let harb = lk::obj(&e, lk::P0, harbinger_of_spring());
    let phantasm = lk::obj(&e, lk::P0, index::MURMURING_PHANTASM);
    let yargle = lk::obj(&e, lk::P0, index::YARGLE_GLUTTON_OF_URBORG);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_geist = lk::obj(&e, lk::P1, index::GEIST_OF_THE_MOORS);
    assert_eq!(pt(&e, harb), (2, 1));

    // Seed MV 2 Spirit (Murmuring Phantasm) and MV 5 Spirit (Yargle) into P0's graveyard.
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
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[yargle], &[]);

    // Non-Spirit Grizzly Bears cannot block; Spirit Geist of the Moors (3/1) can block and kill it.
    let offer = lk::attack(&mut e, &[harb]);
    assert!(
        !lk::may_block(&offer, opp_bear, harb),
        "protection from non-Spirit creatures stops Grizzly Bears from blocking"
    );
    assert!(lk::may_block(&offer, opp_geist, harb));
    lk::block(&mut e, &[(opp_geist, harb)]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(
        options.contains(&phantasm),
        "MV 2 Spirit matches Soulshift 4"
    );
    assert!(
        !options.contains(&yargle),
        "MV 5 Spirit exceeds Soulshift 4"
    );
    lk::aim(&mut e, &[phantasm], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, harb), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, phantasm), Zone::Hand);
}
