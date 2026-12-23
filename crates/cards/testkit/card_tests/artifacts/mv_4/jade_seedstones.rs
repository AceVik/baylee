//! Jade Seedstones, played: three counters, and life for the creature that went into the Golem.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("fa2c984a-6bc1-4ec8-93d7-87f9f06b841e")
}

#[test]
fn three_counters_are_distributed_among_your_creatures() {
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS, index::LLANOWAR_ELVES],
        &[gray_ogre()],
        &[card()],
        &[],
    );
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let elves = kit::obj(&e, P0, index::LLANOWAR_ELVES);
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (1, 3));
    assert_eq!(options.len(), 2, "creatures you control");
    kit::aim(&mut e, &[bears, elves], &[]);
    kit::settle(&mut e);
    let counters = [bears, elves].map(|id| {
        e.state()
            .object(id)
            .unwrap()
            .counters
            .get(baylee_cards_dsl::CounterKind::P1P1)
    });
    assert_eq!(counters[0] + counters[1], 3);
    assert!(
        counters.iter().all(|&n| n >= 1),
        "each target gets one at least: {counters:?}"
    );
}

/// A Grizzly Bears card out of the graveyard: mana value 2.
#[test]
fn the_golem_gains_the_mana_value_of_the_exiled_card() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[index::GRIZZLY_BEARS, index::DIVINATION],
        &[],
    );
    let seedstones = kit::obj(&e, P0, card());
    let bears = kit::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    kit::into_graveyard(&mut e, P0, index::DIVINATION);
    let before = kit::life(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Green, 7)]);
    activate(&mut e, P0, card(), 1);
    assert_eq!(kit::card_choice(&mut e).1, [bears], "a creature card");
    kit::choose(&mut e, &[bears]);
    kit::settle(&mut e);
    assert_eq!(e.state().object(seedstones).unwrap().face_index, 1);
    assert_eq!(pt(&e, seedstones), (7, 7));
    assert_eq!(kit::life(&e, P0), before + 2);
}
