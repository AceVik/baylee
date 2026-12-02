//! `crates/cards/sets/2007/src/lrw/nath_of_the_gilt_leaf.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn nath_of_the_gilt_leaf() -> CardIndex {
    card_index("87a44a87-a2a5-4193-a163-e4846e5b8387")
}

#[test]
fn nath_of_the_gilt_leaf_discards_random_at_upkeep_and_creates_elf() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[nath_of_the_gilt_leaf()])
            .hand(1, &[forest(), forest(), forest()]),
    );
    reach_their_main_phase(&mut e, p1);
    let opp_hand = e.state().zones.list(ZoneLocation::Hand(p1)).len();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![], vec![p1]);
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().zones.list(ZoneLocation::Hand(p1)).len(),
        opp_hand - 1
    );
    let tokens = tokens_of(&e, p0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&e, tokens[0]), (1, 1));
}
