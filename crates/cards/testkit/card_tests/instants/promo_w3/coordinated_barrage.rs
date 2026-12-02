//! `cards/instants/mv_1/coordinated_barrage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::{index, subtypes};

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "690acf56-8af4-4e96-a3a7-c8bbfe524d24"
fn coordinated_barrage() -> CardIndex {
    card_index("690acf56-8af4-4e96-a3a7-c8bbfe524d24")
}

/// Coordinated Barrage (`{W}`): targets only an attacking or blocking creature
/// and deals damage equal to the number of permanents you control of the chosen
/// creature type.
#[test]
fn coordinated_barrage_deals_damage_for_controlled_permanents_of_chosen_type() {
    let mut engine = lk::game(
        SEED,
        &[
            index::LLANOWAR_ELVES,
            index::LLANOWAR_ELVES,
            index::GRIZZLY_BEARS,
        ],
        &[index::OBSIANUS_GOLEM, index::LLANOWAR_ELVES],
        &[coordinated_barrage()],
        &[],
    );
    let golem = lk::obj(&engine, P1, index::OBSIANUS_GOLEM);

    // Not castable outside combat when nothing is attacking or blocking.
    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    assert!(
        !lk::castable(&engine, P0, coordinated_barrage()),
        "requires an attacking or blocking creature"
    );

    // P1 attacks with 4/6 Obsianus Golem; P0 declines blocks and casts Barrage.
    reach_their_main_phase(&mut engine, P1);
    let _ = lk::attack(&mut engine, &[golem]);
    lk::block(&mut engine, &[]);
    lk::to_step(&mut engine, P0, Step::DeclareBlockers);

    lk::float(&mut engine, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut engine, P0, coordinated_barrage());
    lk::aim(&mut engine, &[golem], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });
    engine
        .apply(P0, PlayerAction::ChooseSubtype(subtypes::creature::ELF))
        .expect("choose Elf creature type");
    lk::settle(&mut engine);

    assert_eq!(
        lk::damage_on(&engine, golem),
        2,
        "2 controlled Elves (excludes Bear and opponent's Elf)"
    );
}
