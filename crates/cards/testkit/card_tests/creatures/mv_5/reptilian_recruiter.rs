//! Reptilian Recruiter: a small creature, or any with another Lizard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a12a66b5-ea4a-4a58-b0f0-13152598b7e6")
}

/// Casts it at this creature of the opponent's, tapped before; who controls
/// it then, and whether it is still tapped.
#[track_caller]
fn recruit(yours: &[CardIndex], target: CardIndex) -> (PlayerId, bool) {
    let mut e = kit::game_now(SEED, yours, &[target], &[card()], &[]);
    let theirs = kit::obj(&e, P1, target);
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(theirs)
        .unwrap()
        .status
        .insert(Status::TAPPED);
    e.refresh_offer();
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[theirs]);
    let controller = e.state().object(theirs).unwrap().controller;
    let keywords = e.state().object(theirs).unwrap().characteristics().keywords;
    assert_eq!(keywords.contains(KeywordSet::HASTE), controller == P0);
    (controller, kit::tapped(&e, theirs))
}

/// "If that creature's power is 2 or less or if you control another Lizard,
/// gain control of that creature until end of turn, untap it, and it gains
/// haste until end of turn."
#[test]
fn power_two_or_another_lizard() {
    let (bears, angel) = (index::GRIZZLY_BEARS, index::SERRA_ANGEL);
    assert_eq!(recruit(&[], bears), (P0, false));
    assert_eq!(
        recruit(&[], angel),
        (P1, true),
        "it is a Lizard, not another"
    );
    assert_eq!(recruit(&[card()], angel), (P0, false));
}
