//! Dracoplasm: the totals of what was sacrificed for it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3155c833-8170-4166-8f47-c3c1fad1575a")
}

/// The Bears (2/2) and the Giant (3/3) make it a 5/5, and a Clone of it is one
/// too: the size is part of what it is.
#[test]
fn it_becomes_the_total_of_the_sacrificed() {
    let (bears, giant, clone) = (index::GRIZZLY_BEARS, index::HILL_GIANT, index::CLONE);
    let mut e = kit::game_now(SEED, &[bears, giant], &[], &[card(), clone], &[]);
    let both = [bears, giant].map(|c| kit::obj(&e, P0, c));
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &both);
    let own = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, own), (5, 5));
    assert!(
        both.iter()
            .all(|id| kit::zone_of(&e, *id) == Zone::Graveyard)
    );
    cast_with_floating(&mut e, P0, clone);
    kit::resolve_with(&mut e, &[own]);
    let copies: Vec<_> = e
        .state()
        .battlefield_seen()
        .filter(|id| *id != own && pt(&e, *id) == (5, 5))
        .collect();
    assert_eq!(copies.len(), 1, "the Clone");
}

/// Nothing sacrificed: a 0/0, which dies.
#[test]
fn without_a_sacrifice_it_is_nothing() {
    let mut e = kit::game_now(SEED, &[index::GRIZZLY_BEARS], &[], &[card()], &[]);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[]);
    assert!(on_battlefield(&e, P0, card()).is_none());
    assert!(on_battlefield(&e, P0, index::GRIZZLY_BEARS).is_some());
}
