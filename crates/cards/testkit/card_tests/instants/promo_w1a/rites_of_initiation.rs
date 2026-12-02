//! `cards/sets/2001/src/ody/rites_of_initiation.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "77aa591d-efb5-48b5-98aa-5c8912ede11b"
fn rites_of_initiation() -> CardIndex {
    card_index("77aa591d-efb5-48b5-98aa-5c8912ede11b")
}

/// `Rites of Initiation` ({R}): lets you discard any number of cards at random
/// and gives creatures you control +1/+0 until end of turn for each card discarded.
#[test]
fn rites_of_initiation_discards_at_random_and_pumps_your_creatures_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::LLANOWAR_ELVES],
        &[index::HILL_GIANT],
        &[
            rites_of_initiation(),
            index::MOUNTAIN,
            index::FOREST,
            index::SWAMP,
        ],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let elves = lk::obj(&engine, P0, index::LLANOWAR_ELVES);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P0, rites_of_initiation());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });

    let Pending::ChooseNumber {
        player, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected discard count prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    assert_eq!((min, max), (0, 3));
    engine.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::settle(&mut engine);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(P0)).len(),
        1,
        "2 of 3 cards were discarded at random"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(P0)).len(),
        3,
        "Rites of Initiation plus the 2 discarded cards"
    );
    assert_eq!(pt(&engine, bears), (4, 2), "+2/+0 to your Bears");
    assert_eq!(pt(&engine, elves), (3, 1), "+2/+0 to your Elves");
    assert_eq!(
        pt(&engine, giant),
        (3, 3),
        "opponent's creature is unaffected"
    );

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, elves), (1, 1));
}
