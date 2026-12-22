//! `cards/creatures/artifacts/mv_3/overflow_submatrix.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// One artifact creature a turn from the graveyard, and it is exiled when it
/// dies.
#[test]
fn one_artifact_creature_a_turn_comes_back_with_a_finality_counter() {
    let card = index::OVERFLOW_SUBMATRIX;
    let mut e = kit::game_now(
        SEED,
        &[card],
        &[],
        &[index::ORNITHOPTER, index::MEMNITE, index::LIGHTNING_BOLT],
        &[],
    );
    let first = kit::into_graveyard(&mut e, P0, index::ORNITHOPTER);
    let second = kit::into_graveyard(&mut e, P0, index::MEMNITE);
    e.apply(P0, PlayerAction::CastSpell { card: first })
        .unwrap();
    kit::resolve_with(&mut e, &[]);
    assert_eq!(kit::zone_of(&e, first), Zone::Battlefield);
    assert_eq!(counters_on(&e, first, CounterKind::Finality), 1);
    assert!(
        e.apply(P0, PlayerAction::CastSpell { card: second })
            .is_err()
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[first], &[]);
    assert_eq!(kit::zone_of(&e, first), Zone::Exile);
}
