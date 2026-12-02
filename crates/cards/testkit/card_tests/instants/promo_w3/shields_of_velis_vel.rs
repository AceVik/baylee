//! `cards/instants/mv_1/shields_of_velis_vel.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "7ad6be4e-5c3c-4633-a641-beb06e4129b9"
fn shields_of_velis_vel() -> CardIndex {
    card_index("7ad6be4e-5c3c-4633-a641-beb06e4129b9")
}

/// Shields of Velis Vel (`{W}`, Kindred Instant with Changeling): creatures
/// target player controls get +0/+1 and gain all creature types until end of
/// turn, leaving the other player's creatures unaffected.
#[test]
fn shields_of_velis_vel_buffs_target_players_creatures_with_all_types_uot() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT],
        &[shields_of_velis_vel()],
        &[],
    );
    let spell_id = in_hand(&engine, P0, shields_of_velis_vel()).expect("in hand");
    let spell_ch = engine
        .state()
        .object(spell_id)
        .expect("card")
        .characteristics();
    assert!(spell_ch.keywords.contains(KeywordSet::CHANGELING));
    assert!(spell_ch.types.contains(TypeSet::KINDRED));

    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, P0, shields_of_velis_vel());
    engine.apply(P0, PlayerAction::ChoosePlayer(P0)).unwrap();
    lk::settle(&mut engine);

    assert_eq!(pt(&engine, bears), (2, 3));
    assert_eq!(pt(&engine, lions), (2, 2));
    assert_eq!(pt(&engine, giant), (3, 3), "opponent's creature unchanged");

    for id in [bears, lions] {
        let ch = engine
            .state()
            .object(id)
            .expect("creature")
            .characteristics();
        assert!(ch.subtypes.contains(subtypes::creature::DRAGON));
        assert!(ch.subtypes.contains(subtypes::creature::FAERIE));
    }
    assert!(
        !engine
            .state()
            .object(giant)
            .expect("giant")
            .characteristics()
            .subtypes
            .contains(subtypes::creature::DRAGON),
        "other player's creature did not gain all creature types"
    );

    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert_eq!(pt(&engine, lions), (2, 1));
    assert!(
        !engine
            .state()
            .object(bears)
            .expect("bears")
            .characteristics()
            .subtypes
            .contains(subtypes::creature::DRAGON)
    );
}
