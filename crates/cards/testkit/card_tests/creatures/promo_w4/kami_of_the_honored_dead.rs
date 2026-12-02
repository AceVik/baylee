//! `cards/creatures/promo_w4/kami_of_the_honored_dead.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kami_of_the_honored_dead() -> CardIndex {
    card_index("be6d78c7-b7fb-46a9-99ea-f10d21c3da58")
}

/// Kami of the Honored Dead ({5}{W}{W} 3/5 Flying Spirit):
/// "Flying"
/// "Whenever this creature is dealt damage, you gain that much life."
/// "Soulshift 6"
#[test]
fn kami_of_the_honored_dead_gains_life_on_damage_and_soulshift_6_returns_spirit() {
    let mut e = lk::game(
        SEED,
        &[kami_of_the_honored_dead(), index::YARGLE_GLUTTON_OF_URBORG],
        &[],
        &[lightning_bolt(), lightning_bolt(), vindicate()],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, kami_of_the_honored_dead());
    let yargle = lk::obj(&e, lk::P0, index::YARGLE_GLUTTON_OF_URBORG);
    assert_eq!(pt(&e, kami), (3, 5));
    assert!(keywords(&e, kami).contains(KeywordSet::FLYING));

    // Seed MV 5 Spirit into graveyard.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[yargle], &[]);
    assert_eq!(lk::zone_of(&e, yargle), Zone::Graveyard);

    // Bolt deals 3 damage to 3/5 Kami -> survives and gains 3 life (20 -> 23).
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[kami], &[]);
    assert_eq!(lk::zone_of(&e, kami), Zone::Battlefield);
    assert_eq!(lk::life(&e, lk::P0), 23);

    // Destroy Kami (MV 7) -> Soulshift 6 returns Yargle (MV 5) from graveyard to hand.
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
    lk::aim(&mut e, &[kami], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&yargle), "MV 5 Spirit matches Soulshift 6");
    assert!(!options.contains(&kami), "MV 7 Kami exceeds Soulshift 6");
    lk::aim(&mut e, &[yargle], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, kami), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, yargle), Zone::Hand);
}
