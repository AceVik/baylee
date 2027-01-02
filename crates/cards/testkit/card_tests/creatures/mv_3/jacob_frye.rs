//! `jacob_frye.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// An Assassin card leaves the graveyard, and a copy of it may be cast.
#[test]
fn the_exiled_assassin_is_copied_and_the_copy_cast() {
    let jacob = card_index("31af65c3-602b-4ac9-a25f-dccb88f8f751");
    let royal = index::ROYAL_ASSASSIN;
    let mut e = lk::game_now(SEED, &[jacob], &[], &[royal], &[]);
    let card = lk::into_graveyard(&mut e, P0, royal);
    let attacker = lk::obj(&e, P0, jacob);
    lk::attack(&mut e, &[attacker]);
    lk::go_on(&mut e);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    lk::aim(&mut e, &[card], &[]);
    let (_, copies) = lk::card_choice(&mut e);
    lk::choose(&mut e, &copies);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, card), Zone::Exile);
    assert_eq!(lk::token_names(&e, P0), ["Royal Assassin"]);
}
