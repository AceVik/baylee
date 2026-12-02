//! `cards/instants/mv_2/wings_of_velis_vel.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "0bb2b3cc-d3e6-40e9-a5da-d589e8e8f0bd"
fn wings_of_velis_vel() -> CardIndex {
    card_index("0bb2b3cc-d3e6-40e9-a5da-d589e8e8f0bd")
}

/// Wings of Velis Vel (`{1}{U}`, Kindred Instant with Changeling): target
/// creature becomes base 4/4, gains all creature types, and gains flying until
/// end of turn, reverting after cleanup.
#[test]
fn wings_of_velis_vel_sets_base_4_4_flying_and_all_types_until_end_of_turn() {
    let mut engine = lk::game(
        SEED,
        &[index::LLANOWAR_ELVES],
        &[],
        &[wings_of_velis_vel()],
        &[],
    );
    let spell_id = in_hand(&engine, P0, wings_of_velis_vel()).expect("in hand");
    let spell_ch = engine
        .state()
        .object(spell_id)
        .expect("card")
        .characteristics();
    assert!(spell_ch.keywords.contains(KeywordSet::CHANGELING));
    assert!(spell_ch.types.contains(TypeSet::KINDRED));

    let elf = lk::obj(&engine, P0, index::LLANOWAR_ELVES);
    assert_eq!(pt(&engine, elf), (1, 1));
    assert!(!keywords(&engine, elf).contains(KeywordSet::FLYING));

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, P0, wings_of_velis_vel(), &[elf], &[]);

    assert_eq!(pt(&engine, elf), (4, 4));
    let ch = engine.state().object(elf).expect("elf").characteristics();
    assert!(ch.keywords.contains(KeywordSet::FLYING));
    assert!(ch.subtypes.contains(subtypes::creature::DRAGON));
    assert!(ch.subtypes.contains(subtypes::creature::FAERIE));
    assert!(ch.subtypes.contains(subtypes::creature::ELF));

    // Reverts to 1/1 without flying or all creature types next turn.
    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, elf), (1, 1));
    let ch = engine.state().object(elf).expect("elf").characteristics();
    assert!(!ch.keywords.contains(KeywordSet::FLYING));
    assert!(!ch.subtypes.contains(subtypes::creature::DRAGON));
    assert!(ch.subtypes.contains(subtypes::creature::ELF));
}
