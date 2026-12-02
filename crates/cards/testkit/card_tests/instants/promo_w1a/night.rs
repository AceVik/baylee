//! `cards/sets/2001/src/apc/night.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "cb32ab3e-ef76-4afb-959f-f8cc2d18416e"
fn night() -> CardIndex {
    card_index("cb32ab3e-ef76-4afb-959f-f8cc2d18416e")
}

/// `Night` ({B}): gives target creature -1/-1 until end of turn, killing a 1/1
/// and wearing off on a surviving creature after the turn ends.
#[test]
fn night_shrinks_target_creature_until_eot_and_kills_one_toughness() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::LLANOWAR_ELVES],
        &[night(), night()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let elves = lk::obj(&engine, P1, index::LLANOWAR_ELVES);

    lk::float(&mut engine, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut engine, P0, night());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let slot = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Face(0)))
            .expect("Night (face 0) is offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(slot.index).unwrap()),
            )
            .unwrap();
    }
    lk::aim(&mut engine, &[bears], &[]);
    lk::settle(&mut engine);
    assert_eq!(pt(&engine, bears), (1, 1));
    assert_eq!(pt(&engine, elves), (1, 1));

    cast_with_floating(&mut engine, P0, night());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let slot = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Face(0)))
            .expect("Night (face 0) is offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(slot.index).unwrap()),
            )
            .unwrap();
    }
    lk::aim(&mut engine, &[elves], &[]);
    lk::settle(&mut engine);
    assert!(in_graveyard(&engine, P1, index::LLANOWAR_ELVES).is_some());

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2), "-1/-1 wears off at end of turn");
}

/// `Day` ({2}{W}): creatures target player controls get +1/+1 until end of turn,
/// leaving other players' creatures unaffected.
#[test]
fn day_pumps_only_target_players_creatures_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT],
        &[night()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut engine, P0, night());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let slot = options
            .iter()
            .find(|o| matches!(o.kind, CastModeKind::Face(1)))
            .expect("Day (face 1) is offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(slot.index).unwrap()),
            )
            .unwrap();
    }
    match engine.pending().clone() {
        Pending::ChoosePlayer { options, .. } => {
            assert!(options.contains(&P0) && options.contains(&P1));
            engine.apply(P0, PlayerAction::ChoosePlayer(P0)).unwrap();
        }
        Pending::ChooseTargets { .. } => lk::aim(&mut engine, &[], &[P0]),
        other => panic!("expected target player prompt for Day, got {other:?}"),
    }
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (3, 3));
    assert_eq!(pt(&engine, lions), (3, 2));
    assert_eq!(
        pt(&engine, giant),
        (3, 3),
        "untargeted player's creatures do not get +1/+1"
    );

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, lions), (2, 1));
}
