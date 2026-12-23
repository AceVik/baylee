//! Lost in the Maze: both are tapped, only theirs is stunned.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3a024389-91a1-460c-b4e8-3f212d2b8400")
}

/// "When this enchantment enters, tap X target creatures. Put a stun counter
/// on each of those creatures you don't control." and "Tapped creatures you
/// control have hexproof."
#[test]
fn only_theirs_get_stun_counters() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[bears], &[card()], &[]);
    let (mine, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, bears));
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 2)],
    );
    kit::announce(&mut e, P0, card(), 0, 2, &[], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[mine, theirs], &[]);
    kit::settle(&mut e);
    assert!(kit::tapped(&e, mine) && kit::tapped(&e, theirs));
    assert_eq!(counters_on(&e, mine, CounterKind::Stun), 0);
    assert_eq!(counters_on(&e, theirs, CounterKind::Stun), 1);
    assert!(keywords(&e, mine).contains(KeywordSet::HEXPROOF));
    assert!(!keywords(&e, theirs).contains(KeywordSet::HEXPROOF));
}
