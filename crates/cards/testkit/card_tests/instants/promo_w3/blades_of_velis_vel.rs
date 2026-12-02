//! `cards/instants/mv_2/blades_of_velis_vel.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "9955885b-fad7-4ee6-bd62-48d8a7731044"
fn blades_of_velis_vel() -> CardIndex {
    card_index("9955885b-fad7-4ee6-bd62-48d8a7731044")
}

/// Blades of Velis Vel (`{1}{R}`, Kindred Instant with Changeling): up to two
/// target creatures each get +2/+0 and gain all creature types until end of
/// turn, reverting after cleanup.
#[test]
fn blades_of_velis_vel_pumps_two_creatures_and_grants_all_types_uot() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::HILL_GIANT],
        &[blades_of_velis_vel()],
        &[],
    );
    let card_id = in_hand(&engine, P0, blades_of_velis_vel()).expect("spell in hand");
    let spell_ch = engine
        .state()
        .object(card_id)
        .expect("card")
        .characteristics();
    assert!(spell_ch.keywords.contains(KeywordSet::CHANGELING));
    assert!(spell_ch.types.contains(TypeSet::KINDRED));

    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    lk::cast_at(&mut engine, P0, blades_of_velis_vel(), &[bears, lions], &[]);

    assert_eq!(pt(&engine, bears), (4, 2));
    assert_eq!(pt(&engine, lions), (4, 1));
    assert_eq!(pt(&engine, giant), (3, 3), "untargeted creature unchanged");

    for id in [bears, lions] {
        let ch = engine
            .state()
            .object(id)
            .expect("creature")
            .characteristics();
        assert!(ch.subtypes.contains(subtypes::creature::DRAGON));
        assert!(ch.subtypes.contains(subtypes::creature::FAERIE));
    }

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
            .contains(subtypes::creature::DRAGON),
        "all creature types expired at end of turn"
    );
}
