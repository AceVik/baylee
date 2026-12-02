//! `cards/creatures/lgn/rockshard_elemental.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn rockshard_elemental() -> CardIndex {
    card_index("82cfba28-283f-44f6-8478-fd39ea5a1a29")
}

/// Rockshard Elemental ({5}{R}{R} 4/3 Elemental):
/// "Double strike"
/// "Morph {4}{R}{R}"
#[test]
fn rockshard_elemental_double_strike_kills_hill_giant_in_first_strike_and_hits_twice() {
    let mut e = lk::game(
        SEED,
        &[rockshard_elemental()],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let elem = lk::obj(&e, lk::P0, rockshard_elemental());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    assert_eq!(pt(&e, elem), (4, 3));
    assert!(keywords(&e, elem).contains(KeywordSet::DOUBLE_STRIKE));

    let _ = lk::attack(&mut e, &[elem]);
    lk::block(&mut e, &[(giant, elem)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, index::HILL_GIANT).is_some());
    assert_eq!(lk::zone_of(&e, elem), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, elem), 0);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[elem]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 12);
}

#[test]
fn rockshard_elemental_morph_turns_face_up_with_double_strike() {
    let mut e = lk::game(SEED, &[], &[], &[rockshard_elemental()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, rockshard_elemental());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let elem = lk::obj(&e, lk::P0, rockshard_elemental());
    assert!(
        e.state()
            .object(elem)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, elem), (2, 2));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 4)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: elem,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert!(
        !e.state()
            .object(elem)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, elem), (4, 3));
    assert!(keywords(&e, elem).contains(KeywordSet::DOUBLE_STRIKE));
}
