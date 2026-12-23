//! Sensei Golden-Tail: it trains a creature into a Samurai with bushido 1 for
//! good.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("63305fd4-068f-498b-a01e-0b375c592797")
}

/// "{1}{W}, {T}: Put a training counter on target creature. That creature
/// gains bushido 1 and becomes a Samurai in addition to its other creature
/// types."
#[test]
fn the_trained_creature_keeps_bushido_and_the_type() {
    use baylee_cards_dsl::counters::TRAINING;
    use baylee_core::generated::subtypes::creature::{BEAR, SAMURAI};
    let (bears, wall) = (index::GRIZZLY_BEARS, index::WALL_OF_STONE);
    let mut e = kit::game_now(SEED, &[card(), bears], &[wall], &[], &[]);
    let (pupil, guard) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, wall));
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::use_ability(&mut e, P0, card(), 1, &[pupil], &[]);
    assert_eq!(counters_on(&e, pupil, TRAINING), 1);

    // A later turn, when the ability is long over.
    kit::next_main(&mut e, P0);
    let kinds = &e.state().object(pupil).unwrap().characteristics().subtypes;
    assert!(kinds.contains(SAMURAI) && kinds.contains(BEAR));
    kit::attack(&mut e, &[pupil]);
    kit::block(&mut e, &[(guard, pupil)]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, pupil), (3, 3));
}
