//! `cards/creatures/promo_w4/body_of_jukai.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn body_of_jukai() -> CardIndex {
    card_index("90d33e75-17bd-4fc9-82f5-eff254135df5")
}

/// Body of Jukai ({7}{G}{G} 8/5 Trample Spirit):
/// "Trample"
/// "Soulshift 8 (When this creature dies, you may return target Spirit card
/// with mana value 8 or less from your graveyard to your hand.)"
#[test]
fn body_of_jukai_tramples_and_soulshift_8_returns_spirit_from_graveyard() {
    let mut e = lk::game(
        SEED,
        &[
            body_of_jukai(),
            index::YARGLE_GLUTTON_OF_URBORG,
            grizzly_bears(),
        ],
        &[llanowar_elves()],
        &[lightning_bolt(), lightning_bolt(), vindicate()],
        &[],
    );
    let body = lk::obj(&e, lk::P0, body_of_jukai());
    let yargle = lk::obj(&e, lk::P0, index::YARGLE_GLUTTON_OF_URBORG);
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_elf = lk::obj(&e, lk::P1, llanowar_elves());
    assert_eq!(pt(&e, body), (8, 5));
    assert!(keywords(&e, body).contains(KeywordSet::TRAMPLE));

    // Trample: 8/5 blocked by 1/1 deals 7 excess damage to defending player.
    let _offer = lk::attack(&mut e, &[body]);
    lk::block(&mut e, &[(opp_elf, body)]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 13);

    // Put MV 5 Spirit (Yargle) and non-Spirit (Grizzly Bears) into graveyard.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[yargle], &[]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[bear], &[]);
    assert_eq!(lk::zone_of(&e, yargle), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, bear), Zone::Graveyard);

    // Kill Body of Jukai (MV 9): Soulshift 8 can target Yargle (MV 5), not Bear or itself.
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
    lk::aim(&mut e, &[body], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&yargle));
    assert!(
        !options.contains(&bear),
        "non-Spirit is not a legal Soulshift target"
    );
    assert!(!options.contains(&body), "MV 9 exceeds Soulshift 8");
    lk::aim(&mut e, &[yargle], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, body), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, yargle), Zone::Hand);
}
