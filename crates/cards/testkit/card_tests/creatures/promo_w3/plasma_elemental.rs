//! `cards/creatures/promo_w3/plasma_elemental.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn plasma_elemental() -> CardIndex {
    card_index("419c501f-c107-4166-b56d-631672f2a5cc")
}

/// Plasma Elemental ({5}{U} 4/1 Elemental):
/// "This creature can't be blocked."
#[test]
fn plasma_elemental_cannot_be_blocked_and_deals_four_combat_damage() {
    let mut e = lk::game(
        SEED,
        &[plasma_elemental()],
        &[grizzly_bears(), air_elemental()],
        &[],
        &[],
    );
    let plasma = lk::obj(&e, lk::P0, plasma_elemental());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());
    let opp_air = lk::obj(&e, lk::P1, air_elemental());
    assert_eq!(pt(&e, plasma), (4, 1));
    assert!(keywords(&e, plasma).contains(KeywordSet::UNBLOCKABLE));

    let offer = lk::attack(&mut e, &[plasma]);
    assert!(!lk::may_block(&offer, opp_bear, plasma));
    assert!(!lk::may_block(&offer, opp_air, plasma));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);
}
