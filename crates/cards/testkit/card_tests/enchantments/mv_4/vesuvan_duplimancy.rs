//! `vesuvan_duplimancy.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// A spell at your one legendary creature copies it without the legend, and
/// a spell at somebody else's creature copies nothing.
#[test]
fn the_copy_of_a_legend_is_no_legend() {
    let duplimancy = card_index("6058fab1-9878-42b7-93be-b0a5aa99bd6d");
    let growth = index::GIANT_GROWTH;
    let hound = index::ISAMARU_HOUND_OF_KONDA;
    let mut e = lk::game_now(
        SEED,
        &[duplimancy, hound],
        &[index::GRIZZLY_BEARS],
        &[growth, growth],
        &[],
    );
    let bears = lk::obj(&e, P1, index::GRIZZLY_BEARS);
    let isamaru = lk::obj(&e, P0, hound);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut e, P0, growth, &[bears], &[]);
    assert!(tokens_of(&e, P0).is_empty());
    lk::cast_at(&mut e, P0, growth, &[isamaru], &[]);
    assert_eq!(lk::token_names(&e, P0), ["Isamaru, Hound of Konda"]);
    assert_eq!(lk::zone_of(&e, isamaru), Zone::Battlefield);
    assert_eq!(
        pt(&e, tokens_of(&e, P0)[0]),
        (2, 2),
        "the spell is not copied"
    );
}
