//! `cards/creatures/promo_w6f/lockjaw_snapper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn lockjaw_snapper() -> CardIndex {
    card_index("fadb0d89-0345-4edd-9546-dd4664e751f7")
}

/// Lockjaw Snapper ({4} 2/2 Artifact Creature — Scarecrow):
/// "Wither"
/// "When this creature dies, put a -1/-1 counter on each creature with a -1/-1
/// counter on it."
#[test]
fn lockjaw_snapper_deals_wither_counters_and_adds_one_more_to_marked_creatures_on_death() {
    let mut e = lk::game(
        SEED,
        &[lockjaw_snapper()],
        &[giant_spider(), grizzly_bears()],
        &[],
        &[],
    );
    let snapper = lk::obj(&e, lk::P0, lockjaw_snapper());
    let spider = lk::obj(&e, lk::P1, giant_spider());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, snapper), (2, 2));
    assert!(keywords(&e, snapper).contains(KeywordSet::WITHER));

    // Giant Spider (2/4) blocks Lockjaw Snapper (2/2): Spider gets 2 wither -1/-1
    // counters and kills Snapper, whose dies trigger puts a 3rd -1/-1 counter on
    // Spider while leaving counterless Grizzly Bears untouched.
    let offer = lk::attack(&mut e, &[snapper]);
    assert!(lk::may_block(&offer, spider, snapper));
    lk::block(&mut e, &[(spider, snapper)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, snapper), Zone::Graveyard);
    assert_eq!(counters_on(&e, spider, CounterKind::M1M1), 3);
    assert_eq!(pt(&e, spider), (-1, 1));
    assert_eq!(counters_on(&e, bear, CounterKind::M1M1), 0);
    assert_eq!(pt(&e, bear), (2, 2));
}
