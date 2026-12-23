//! Rise and Shine, played: one artifact stands up as a 4/4, or with overload all of yours.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("59925461-99f5-4217-8343-49c9b1ce24c1")
}

fn board() -> Engine<RegistryLookup> {
    kit::game_now(
        SEED,
        &[index::MIND_STONE, index::BONESPLITTER, ornithopter()],
        &[index::MIND_STONE],
        &[card()],
        &[],
    )
}

fn is_creature(e: &Engine<RegistryLookup>, id: ObjectId) -> bool {
    e.state()
        .object(id)
        .unwrap()
        .characteristics()
        .types
        .contains(TypeSet::CREATURE)
}

#[test]
fn the_target_becomes_a_creature_with_four_counters() {
    let mut e = board();
    let stone = kit::obj(&e, P0, index::MIND_STONE);
    let axe = kit::obj(&e, P0, index::BONESPLITTER);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::cast_modal(&mut e, P0, card(), 0, 0, &[stone], &[]);
    assert_eq!(pt(&e, stone), (4, 4));
    assert!(is_creature(&e, stone));
    assert!(
        e.state()
            .object(stone)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::ARTIFACT)
    );
    assert!(!is_creature(&e, axe));
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, stone), (4, 4), "it stays a creature");
}

#[test]
fn overloaded_it_raises_each_noncreature_artifact_you_control() {
    let mut e = board();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
    kit::cast_modal(&mut e, P0, card(), 1, 0, &[], &[]);
    assert_eq!(pt(&e, kit::obj(&e, P0, index::MIND_STONE)), (4, 4));
    assert_eq!(pt(&e, kit::obj(&e, P0, index::BONESPLITTER)), (4, 4));
    assert_eq!(
        pt(&e, kit::obj(&e, P0, ornithopter())),
        (0, 2),
        "already a creature"
    );
    assert!(
        !is_creature(&e, kit::obj(&e, P1, index::MIND_STONE)),
        "theirs is left alone"
    );
}
