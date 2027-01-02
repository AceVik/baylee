//! `sunforger.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Unattached for {R}{W}, it casts a red or white instant out of the library,
/// and the creature it leaves is small again.
#[test]
fn it_leaves_the_creature_to_cast_an_instant_from_the_library() {
    let sunforger = card_index("d1421070-a3cc-4af3-bf91-0f97372f4161");
    let mut e = lk::game_now(
        SEED,
        &[sunforger, index::GRIZZLY_BEARS],
        &[],
        &[index::LIGHTNING_BOLT, index::GIANT_GROWTH],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let growth = lk::put_on_top(&mut e, P0, index::GIANT_GROWTH);
    let bolt = lk::put_on_top(&mut e, P0, index::LIGHTNING_BOLT);
    lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    lk::use_ability(&mut e, P0, sunforger, 0, &[bears], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::White, 1)]);
    assert_eq!(pt(&e, bears), (6, 2));
    activate(&mut e, P0, sunforger, 2);
    assert_eq!(pt(&e, bears), (2, 2), "unattaching is the cost");
    lk::go_on(&mut e);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        panic!("the search was expected, got {:?}", e.pending());
    };
    assert_eq!(options, [bolt], "{growth:?} is green");
    lk::choose(&mut e, &[bolt]);
    lk::resolve_with(&mut e, &[bolt]);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Graveyard, "cast and resolved");
}
