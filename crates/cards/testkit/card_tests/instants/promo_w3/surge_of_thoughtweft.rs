//! `cards/instants/mv_2/surge_of_thoughtweft.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "76aea8c6-3bab-45e9-afb4-65e5597bb2fa"
fn surge_of_thoughtweft() -> CardIndex {
    card_index("76aea8c6-3bab-45e9-afb4-65e5597bb2fa")
}

/// Surge of Thoughtweft (`{1}{W}`): gives creatures you control +1/+1 until end
/// of turn, drawing a card if and only if you control a Kithkin.
#[test]
fn surge_of_thoughtweft_pumps_team_and_draws_only_with_kithkin() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[
            surge_of_thoughtweft(),
            surge_of_thoughtweft(),
            index::KNIGHT_OF_MEADOWGRAIN,
        ],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);
    let lib_before = library_size(&engine, P0);

    // Without a Kithkin: team +1/+1 only, no card drawn.
    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut engine, P0, surge_of_thoughtweft());
    lk::settle(&mut engine);
    assert_eq!(pt(&engine, bears), (3, 3));
    assert_eq!(pt(&engine, giant), (3, 3), "opponent's creature unaffected");
    assert_eq!(
        library_size(&engine, P0),
        lib_before,
        "no draw without a Kithkin"
    );

    // Deploy Knight of Meadowgrain (Kithkin), then cast second Surge -> pumps
    // both P0 creatures and draws 1 card.
    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut engine, P0, index::KNIGHT_OF_MEADOWGRAIN);
    lk::settle(&mut engine);
    let knight = lk::obj(&engine, P0, index::KNIGHT_OF_MEADOWGRAIN);

    lk::float(&mut engine, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut engine, P0, surge_of_thoughtweft());
    lk::settle(&mut engine);
    assert_eq!(pt(&engine, bears), (4, 4));
    assert_eq!(pt(&engine, knight), (3, 3));
    assert_eq!(pt(&engine, giant), (3, 3));
    assert_eq!(
        library_size(&engine, P0),
        lib_before - 1,
        "drew 1 card because P0 controls a Kithkin"
    );

    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, knight), (2, 2));
}
