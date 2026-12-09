//! `cards/sets/2006/src/tsp/corpulent_corpse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn corpulent_corpse() -> CardIndex {
    card_index("b3a84b75-a6a2-4521-a9f1-92596796c703")
}

#[test]
fn corpulent_corpse_suspends_five_enters_with_haste_and_has_fear() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears(), index::BOG_IMP, index::ORNITHOPTER],
        &[corpulent_corpse()],
        &[],
    );
    let corpse_card = in_hand(&e, lk::P0, corpulent_corpse()).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    e.apply(lk::P0, PlayerAction::Suspend { card: corpse_card })
        .unwrap();
    assert_eq!(lk::zone_of(&e, corpse_card), Zone::Exile);
    assert_eq!(counters_on(&e, corpse_card, CounterKind::Time), 5);

    for i in 0..4 {
        reach_their_main_phase(&mut e, lk::P1);
        reach_their_main_phase(&mut e, lk::P0);
        assert_eq!(counters_on(&e, corpse_card, CounterKind::Time), 4 - i);
        assert_eq!(lk::zone_of(&e, corpse_card), Zone::Exile);
    }

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let corpse = lk::obj(&e, lk::P0, corpulent_corpse());
    assert_eq!(pt(&e, corpse), (3, 3));
    assert!(keywords(&e, corpse).contains(KeywordSet::HASTE));

    let offer = lk::attack(&mut e, &[corpse]);
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    let imp = lk::obj(&e, lk::P1, index::BOG_IMP);
    let thopter = lk::obj(&e, lk::P1, index::ORNITHOPTER);
    assert!(
        !lk::may_block(&offer, bear, corpse),
        "fear blocks green bear"
    );
    assert!(
        lk::may_block(&offer, imp, corpse),
        "black creature can block"
    );
    assert!(lk::may_block(&offer, thopter, corpse), "artifact can block");

    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
}
