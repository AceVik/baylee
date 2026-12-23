//! Mirrormind Crown (ECL), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn crown() -> CardIndex {
    card_index("353db389-b829-4e66-85d5-6018bc87c3e0")
}

fn alarm(e: &mut Engine<RegistryLookup>) {
    lk::float(e, lk::P0, &[(ManaColor::White, 2)]);
    lk::cast_until_asked(e, lk::P0, index::RAISE_THE_ALARM);
}

/// "As long as this Equipment is attached to a creature, the first time you
/// would create one or more tokens each turn, you may instead create that many
/// tokens that are copies of equipped creature. Equip {2}"
#[test]
fn mirrormind_crown_copies_the_equipped_creature_once_each_turn() {
    let mut e = lk::game_now(
        SEED,
        &[crown(), index::GRIZZLY_BEARS],
        &[],
        &[index::RAISE_THE_ALARM; 3],
        &[],
    );
    let crown_id = lk::obj(&e, lk::P0, crown());
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    lk::use_ability(&mut e, lk::P0, crown(), 1, &[bears], &[]);
    assert_eq!(e.state().object(crown_id).unwrap().attached_to, Some(bears));
    assert_eq!(lk::pool_total(&e, lk::P0), 0, "equip {{2}}");

    alarm(&mut e);
    lk::may(&mut e, lk::P0, true);
    assert_eq!(lk::token_names(&e, lk::P0), ["Grizzly Bears"; 2]);
    alarm(&mut e);
    assert!(stack_is_empty(&e), "once each turn");
    assert_eq!(lk::token_names(&e, lk::P0)[2..], ["Soldier", "Soldier"]);

    // "Each turn": an opponent's as well.
    lk::to_step(&mut e, lk::P1, baylee_engine::turn::Step::Upkeep);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    alarm(&mut e);
    lk::may(&mut e, lk::P0, false);
    assert_eq!(lk::token_names(&e, lk::P0)[4..], ["Soldier", "Soldier"]);
}

/// Attached to nothing it offers nothing.
#[test]
fn mirrormind_crown_on_the_table_does_nothing() {
    let mut e = lk::game_now(
        SEED,
        &[crown(), index::GRIZZLY_BEARS],
        &[],
        &[index::RAISE_THE_ALARM],
        &[],
    );
    alarm(&mut e);
    assert!(stack_is_empty(&e));
    assert_eq!(lk::token_names(&e, lk::P0), ["Soldier"; 2]);
}
