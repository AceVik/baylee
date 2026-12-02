//! `crates/cards/sets/2004/src/chk/kokusho_the_evening_star.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn kokusho_the_evening_star() -> CardIndex {
    card_index("cf631c93-b7fb-4e4f-b405-3778c15b1117")
}

/// Kokusho, the Evening Star ({4}{B}{B} 5/5 Legendary Dragon Spirit):
/// "Flying. When Kokusho dies, each opponent loses 5 life. You gain life equal
/// to the life lost this way."
#[test]
fn kokusho_the_evening_star_drains_each_opponent_in_multiplayer_on_death() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let p2 = PlayerId::new(2);
    let mut e = Duel::table(SEED, swamp(), 3)
        .battlefield(0, &[kokusho_the_evening_star()])
        .hand(0, &[index::LIGHTNING_BOLT, index::LIGHTNING_BOLT])
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, p0);

    let kokusho = lk::obj(&e, p0, kokusho_the_evening_star());
    assert!(keywords(&e, kokusho).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, kokusho), (5, 5));

    // Kill 5/5 Kokusho with two Lightning Bolts -> both opponents lose 5, P0 gains 10.
    lk::float(&mut e, p0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut e, p0, index::LIGHTNING_BOLT, &[kokusho], &[]);
    lk::cast_at(&mut e, p0, index::LIGHTNING_BOLT, &[kokusho], &[]);

    assert_eq!(lk::zone_of(&e, kokusho), Zone::Graveyard);
    assert_eq!(lk::life(&e, p1), 15);
    assert_eq!(lk::life(&e, p2), 15);
    assert_eq!(
        lk::life(&e, p0),
        30,
        "gained total life lost across 2 opponents"
    );
}
