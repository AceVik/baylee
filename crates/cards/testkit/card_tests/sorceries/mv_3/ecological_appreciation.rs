//! `ecological_appreciation.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// It looks in the library and the graveyard. Of three cards an opponent
/// shuffles two away, and the third enters.
#[test]
fn what_the_opponent_leaves_enters() {
    let appreciation = card_index("0635ab65-fc1a-4e43-9e11-3a1ad3093830");
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[
            appreciation,
            index::GRIZZLY_BEARS,
            index::ELVISH_MYSTIC,
            index::RUNECLAW_BEAR,
            index::SHIVAN_DRAGON,
        ],
        &[],
    );
    let dragon = lk::put_on_top(&mut e, P0, index::SHIVAN_DRAGON);
    let grizzly = lk::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
    let mystic = lk::put_on_top(&mut e, P0, index::ELVISH_MYSTIC);
    let runeclaw = lk::into_graveyard(&mut e, P0, index::RUNECLAW_BEAR);
    let spell = in_hand(&e, P0, appreciation).unwrap();
    lk::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    lk::announce(&mut e, P0, appreciation, 0, 2, &[], &[]);
    lk::go_on(&mut e);
    let (asked, offered) = lk::card_choice(&mut e);
    assert_eq!(asked, P0);
    assert!(!offered.contains(&dragon), "mana value 6 is more than X");
    lk::choose(&mut e, &[grizzly, mystic, runeclaw]);
    if matches!(e.pending(), Pending::ChoosePlayer { .. }) {
        e.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    }
    assert_eq!(lk::card_choice(&mut e).0, P1);
    lk::choose(&mut e, &[grizzly, mystic]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, grizzly), Zone::Library);
    assert_eq!(lk::zone_of(&e, mystic), Zone::Library);
    assert_eq!(lk::zone_of(&e, runeclaw), Zone::Battlefield);
    assert_eq!(lk::zone_of(&e, spell), Zone::Exile);
}
