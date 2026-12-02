//! `cards/instants/mv_2/pack_s_disdain.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "8b5659bd-a272-44cd-811f-9feec7d9825f"
fn pack_s_disdain() -> CardIndex {
    card_index("8b5659bd-a272-44cd-811f-9feec7d9825f")
}

/// Pack's Disdain (`{1}{B}`): chooses a creature type and gives target creature
/// -1/-1 until end of turn for each permanent of that type you control.
#[test]
fn pack_s_disdain_shrinks_target_by_controlled_permanents_of_chosen_type() {
    let mut engine = lk::game(
        SEED,
        &[
            index::LLANOWAR_ELVES,
            index::LLANOWAR_ELVES,
            index::GRIZZLY_BEARS,
        ],
        &[index::OBSIANUS_GOLEM, index::LLANOWAR_ELVES],
        &[pack_s_disdain()],
        &[],
    );
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    lk::float(&mut engine, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut engine, P0, pack_s_disdain());
    lk::aim(&mut engine, &[golem], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    engine
        .apply(P0, PlayerAction::ChooseSubtype(subtypes::creature::ELF))
        .expect("choose Elf");
    lk::settle(&mut engine);

    assert_eq!(
        pt(&engine, golem),
        (2, 4),
        "-2/-2 from P0's 2 Elves (excludes Bear and P1's Elf)"
    );

    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(pt(&engine, golem), (4, 6));
}
