//! Scythecat Cub, played through three lands in one turn: a counter, a doubling, a counter.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("929117cd-caa6-402b-9d7b-1f684d75695c")
}

/// A land enters and its trigger resolves with this target.
fn land(e: &mut Engine<RegistryLookup>, target: ObjectId) {
    kit::float(e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(e, P0, index::RAMPANT_GROWTH);
    kit::card_choice(e);
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    kit::choose(e, &options[..1]);
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    kit::aim(e, &[target], &[]);
    kit::settle(e);
}

#[test]
fn the_second_time_doubles_instead_and_the_third_adds_one_again() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre()],
        &[serra_angel()],
        &[
            index::RAMPANT_GROWTH,
            index::RAMPANT_GROWTH,
            index::RAMPANT_GROWTH,
            index::RAMPANT_GROWTH,
        ],
        &[],
    );
    let cub = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::set_counters(&mut e, ogre, CounterKind::P1P1, 3);
    land(&mut e, cub);
    assert_eq!(counters_on(&e, cub, CounterKind::P1P1), 1);
    land(&mut e, ogre);
    assert_eq!(
        counters_on(&e, ogre, CounterKind::P1P1),
        6,
        "doubled, and no counter besides"
    );
    land(&mut e, cub);
    assert_eq!(
        counters_on(&e, cub, CounterKind::P1P1),
        2,
        "one more, not doubled"
    );
    kit::next_main(&mut e, P0);
    land(&mut e, cub);
    assert_eq!(
        counters_on(&e, cub, CounterKind::P1P1),
        3,
        "a new turn counts from one"
    );
    assert_eq!(kit::life(&e, P1), 20);
}
