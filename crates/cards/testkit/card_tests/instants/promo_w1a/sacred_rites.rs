//! `cards/sets/2001/src/ody/sacred_rites.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "860a0e32-135b-4972-a1af-ebac60cae08f"
fn sacred_rites() -> CardIndex {
    card_index("860a0e32-135b-4972-a1af-ebac60cae08f")
}

/// `Sacred Rites` ({W}): lets you discard any number of cards and gives
/// creatures you control +0/+1 until end of turn for each card discarded.
#[test]
fn sacred_rites_discards_chosen_cards_and_pumps_your_creatures_toughness() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT],
        &[sacred_rites(), index::PLAINS, index::FOREST, index::SWAMP],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let p = in_hand(&engine, P0, index::PLAINS).unwrap();
    let f = in_hand(&engine, P0, index::FOREST).unwrap();

    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, P0, sacred_rites());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected discard prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    assert_eq!((min, max), (0, 3));
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![p, f],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, P0, index::PLAINS).is_some());
    assert!(in_graveyard(&engine, P0, index::FOREST).is_some());
    assert!(in_hand(&engine, P0, index::SWAMP).is_some());
    assert_eq!(pt(&engine, bears), (2, 4), "+0/+2 to Bears");
    assert_eq!(pt(&engine, lions), (2, 3), "+0/+2 to Lions");
    assert_eq!(pt(&engine, giant), (3, 3), "opponent's creature unaffected");

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, lions), (2, 1));
}
