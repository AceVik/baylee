//! `cards/sets/2001/src/ody/mudhole.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "ce5ca56a-fce8-4e19-807f-7b8638fe4bcf"
fn mudhole() -> CardIndex {
    card_index("ce5ca56a-fce8-4e19-807f-7b8638fe4bcf")
}

/// `Mudhole` ({2}{R}): target player exiles all land cards from their graveyard,
/// leaving nonland cards and other players' graveyards untouched.
#[test]
fn mudhole_exiles_only_land_cards_from_target_players_graveyard() {
    let mut engine = lk::game(
        SEED,
        &[index::FOREST],
        &[index::PLAINS, index::ISLAND, index::GRIZZLY_BEARS],
        &[mudhole()],
        &[],
    );
    let p0_forest = lk::obj(&engine, P0, index::FOREST);
    let p1_plains = lk::obj(&engine, P1, index::PLAINS);
    let p1_island = lk::obj(&engine, P1, index::ISLAND);
    let p1_bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);

    bury(&mut engine, &[p0_forest, p1_plains, p1_island, p1_bears]);
    lk::float(&mut engine, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut engine, P0, mudhole());
    match engine.pending().clone() {
        Pending::ChoosePlayer { options, .. } => {
            assert!(options.contains(&P0) && options.contains(&P1));
            engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
        }
        Pending::ChooseTargets { .. } => lk::aim(&mut engine, &[], &[P1]),
        other => panic!("expected target player prompt, got {other:?}"),
    }
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, p1_plains), Zone::Exile);
    assert_eq!(lk::zone_of(&engine, p1_island), Zone::Exile);
    assert_eq!(
        lk::zone_of(&engine, p1_bears),
        Zone::Graveyard,
        "nonland cards in the target player's graveyard stay put"
    );
    assert_eq!(
        lk::zone_of(&engine, p0_forest),
        Zone::Graveyard,
        "untargeted player's land card is unaffected"
    );
}
