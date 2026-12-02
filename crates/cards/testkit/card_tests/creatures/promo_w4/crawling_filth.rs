//! `cards/creatures/promo_w4/crawling_filth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn crawling_filth() -> CardIndex {
    card_index("d76522e0-324f-4ec9-b36e-0fe7448aae69")
}

/// Crawling Filth ({5}{B} 2/2 Fear Spirit):
/// "Fear"
/// "Soulshift 5 (When this creature dies, you may return target Spirit card
/// with mana value 5 or less from your graveyard to your hand.)"
#[test]
fn crawling_filth_has_fear_and_soulshift_5() {
    let mut e = lk::game(
        SEED,
        &[crawling_filth(), index::YARGLE_GLUTTON_OF_URBORG],
        &[grizzly_bears(), scathe_zombies(), ornithopter()],
        &[lightning_bolt(), lightning_bolt()],
        &[],
    );
    let filth = lk::obj(&e, lk::P0, crawling_filth());
    let yargle = lk::obj(&e, lk::P0, index::YARGLE_GLUTTON_OF_URBORG);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_zombie = lk::obj(&e, lk::P1, scathe_zombies());
    let opp_thopter = lk::obj(&e, lk::P1, ornithopter());
    assert_eq!(pt(&e, filth), (2, 2));
    assert!(keywords(&e, filth).contains(KeywordSet::FEAR));

    // Fear restricts blockers to black and/or artifact creatures.
    let offer = lk::attack(&mut e, &[filth]);
    assert!(!lk::may_block(&offer, opp_bear, filth));
    assert!(lk::may_block(&offer, opp_zombie, filth));
    assert!(lk::may_block(&offer, opp_thopter, filth));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    // Put MV 5 Spirit into graveyard, then kill Crawling Filth (MV 6).
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[yargle], &[]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[filth], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&yargle), "MV 5 Spirit matches Soulshift 5");
    assert!(!options.contains(&filth), "MV 6 exceeds Soulshift 5");
    lk::aim(&mut e, &[yargle], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, filth), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, yargle), Zone::Hand);
}
