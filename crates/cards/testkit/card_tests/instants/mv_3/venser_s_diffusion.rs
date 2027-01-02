//! `venser_s_diffusion.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// A suspended card returns to its owner's hand and loses its clock; a land
/// is no target.
#[test]
fn a_suspended_card_comes_back_to_hand() {
    let (diffusion, visions) = (index::VENSER_S_DIFFUSION, index::ANCESTRAL_VISION);
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[diffusion, visions],
        &[],
    );
    lk::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    let card = in_hand(&e, P0, visions).unwrap();
    e.apply(P0, PlayerAction::Suspend { card }).unwrap();
    lk::settle(&mut e);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, diffusion);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    assert!(options.contains(&card) && options.contains(&bears));
    assert!(
        options.iter().all(|&id| id == card || id == bears),
        "no land"
    );
    lk::aim(&mut e, &[card], &[]);
    lk::settle(&mut e);
    assert_eq!(in_hand(&e, P0, visions), Some(card));
    assert_eq!(counters_on(&e, card, CounterKind::Time), 0);
}
