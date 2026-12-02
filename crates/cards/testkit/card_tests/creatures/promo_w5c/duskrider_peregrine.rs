//! `cards/sets/2006/src/tsp/duskrider_peregrine.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn duskrider_peregrine() -> CardIndex {
    card_index("2fdde5f7-a235-43a4-88a5-2faaf5900bd6")
}

#[test]
fn duskrider_peregrine_suspends_three_has_protection_from_black_and_haste() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::BOG_IMP],
        &[duskrider_peregrine()],
        &[],
    );
    let card = in_hand(&e, lk::P0, duskrider_peregrine()).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 2)]);
    e.apply(lk::P0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(counters_on(&e, card, CounterKind::Time), 3);

    for _ in 0..2 {
        reach_their_main_phase(&mut e, lk::P1);
        reach_their_main_phase(&mut e, lk::P0);
    }
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let bird = lk::obj(&e, lk::P0, duskrider_peregrine());
    assert_eq!(pt(&e, bird), (3, 3));
    assert!(keywords(&e, bird).contains(KeywordSet::FLYING));
    assert!(keywords(&e, bird).contains(KeywordSet::HASTE));

    let imp = lk::obj(&e, lk::P1, index::BOG_IMP);
    let offer = lk::attack(&mut e, &[bird]);
    assert!(
        !lk::may_block(&offer, imp, bird),
        "protection from black stops black flyer from blocking"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
}
