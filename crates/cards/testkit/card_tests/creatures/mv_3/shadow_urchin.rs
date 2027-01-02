//! `shadow_urchin.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "Exile that many cards from the top of your library. Until your next end
/// step, you may play those cards": still in your next turn.
#[test]
fn counters_are_cards_to_play() {
    let urchin = card_index("86bd332f-ba61-49a4-ad31-de4d7e3638c6");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[urchin, bears], &[], &[index::MURDER], &[]);
    let id = lk::obj(&e, P0, bears);
    lk::set_counters(&mut e, id, CounterKind::Stun, 1);
    let first = lk::top_of(&e, P0, 2);
    lk::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    lk::cast_at(&mut e, P0, index::MURDER, &[id], &[]);
    assert_eq!(lk::zone_of(&e, first[0]), Zone::Exile);
    assert_eq!(lk::zone_of(&e, first[1]), Zone::Library);
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority was expected, got {:?}", e.pending());
    };
    assert!(legal.lands.contains(&first[0]));
}
