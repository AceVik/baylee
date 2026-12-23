//! `cards/2025-q1/src/dft/carrion_cruiser.rs`, played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::P0;

fn carrion_cruiser() -> CardIndex {
    card_index("98a61659-9882-417c-9c16-16ebb26f9037")
}

/// Casts the Cruiser over a library with two creature cards on top and stops
/// at the question which card returns; answers the two milled cards.
#[track_caller]
fn cruiser_enters(revision: u16) -> (Engine<RegistryLookup>, [ObjectId; 2]) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[],
        &[],
        &[
            carrion_cruiser(),
            index::GRIZZLY_BEARS,
            index::LLANOWAR_ELVES,
        ],
        &[],
    );
    let milled = [index::GRIZZLY_BEARS, index::LLANOWAR_ELVES]
        .map(|card| lk::put_on_top(&mut e, P0, card));
    lk::float(&mut e, P0, &ManaColor::ALL.map(|color| (color, 5)));
    cast_with_floating(&mut e, P0, carrion_cruiser());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    for card in milled {
        assert_eq!(lk::zone_of(&e, card), Zone::Graveyard, "two cards milled");
    }
    (e, milled)
}

/// "When this Vehicle enters, mill two cards. Then **return** a creature or
/// Vehicle card from your graveyard to your hand." The sentence has no "you
/// may", so a card there is returned. Below rules revision 6 the player could
/// leave it.
#[test]
fn a_creature_card_in_the_graveyard_must_be_returned() {
    let nothing = || PlayerAction::ChooseObjects { objects: vec![] };

    let (mut e, [bears, elves]) = cruiser_enters(6);
    let Pending::ChooseCards { options, min, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(min, 1);
    assert!(options.contains(&bears) && options.contains(&elves));
    assert!(e.apply(P0, nothing()).is_err(), "declining is no answer");
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Hand);
    assert_eq!(lk::zone_of(&e, elves), Zone::Graveyard);

    let (mut e, [bears, elves]) = cruiser_enters(5);
    e.apply(P0, nothing())
        .expect("a recorded game keeps its answer");
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, elves), Zone::Graveyard);
}

/// "Crew 1": a creature with power 1 makes it a 3/2 creature.
#[test]
fn one_power_crews_it() {
    let mut e = lk::game_at(
        6,
        SEED,
        &[carrion_cruiser(), index::LLANOWAR_ELVES],
        &[],
        &[],
        &[],
    );
    let cruiser = lk::obj(&e, P0, carrion_cruiser());
    let elves = lk::obj(&e, P0, index::LLANOWAR_ELVES);
    activate(&mut e, P0, carrion_cruiser(), 0);
    lk::resolve_with(&mut e, &[elves]);
    assert!(lk::tapped(&e, elves));
    assert_eq!(pt(&e, cruiser), (3, 2));
    assert!(lk::attackers_offered(&mut e).contains(&cruiser));
}
