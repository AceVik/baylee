//! Deathmask Nezumi — {2}{B} — Creature — Rat Shaman (2/2)
//! "As long as you have seven or more cards in hand, this creature gets +2/+1 and has fear."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn deathmask_nezumi() -> CardIndex {
    card_index("fede7174-261c-4724-b6b0-f2a71f8ff53f")
}

fn ornithopter() -> CardIndex {
    card_index("a3a98bc9-caa0-49b7-951c-fe4e4f54e4ba")
}

#[test]
fn deathmask_nezumi_gains_plus_2_1_and_fear_with_seven_or_more_cards_in_hand() {
    let mut e = lk::game(
        13,
        &[deathmask_nezumi()],
        &[grizzly_bears()],
        &[
            ornithopter(),
            swamp(),
            swamp(),
            swamp(),
            swamp(),
            swamp(),
            swamp(),
        ],
        &[],
    );
    let nezumi = lk::obj(&e, lk::P0, deathmask_nezumi());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, nezumi), (4, 3));
    assert!(keywords(&e, nezumi).contains(KeywordSet::FEAR));

    cast_with_floating(&mut e, lk::P0, ornithopter());
    lk::settle(&mut e);
    assert_eq!(pt(&e, nezumi), (2, 2));
    assert!(!keywords(&e, nezumi).contains(KeywordSet::FEAR));

    let blocks = lk::attack(&mut e, &[nezumi]);
    assert!(lk::may_block(&blocks, bears, nezumi));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
}
