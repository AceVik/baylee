//! `voidwing_hybrid.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "When you proliferate, return this card from your graveyard to your hand";
/// Scheming Aspirant hears it from the battlefield.
#[test]
fn it_comes_back_for_a_proliferation() {
    let hybrid = card_index("0dab592c-a230-408d-a383-044e561dbe5d");
    let aspirant = card_index("cf4a3b1a-4b87-473e-be1f-3aa3da45c28e");
    let mut e = lk::game_now(
        SEED,
        &[aspirant],
        &[],
        &[hybrid, index::STEADY_PROGRESS],
        &[],
    );
    let id = lk::into_graveyard(&mut e, P0, hybrid);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, index::STEADY_PROGRESS);
    lk::resolve_with(&mut e, &[]);
    assert_eq!(lk::zone_of(&e, id), Zone::Hand);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (22, 18));
}
