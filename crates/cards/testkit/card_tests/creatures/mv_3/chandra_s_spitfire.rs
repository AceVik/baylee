//! `cards/creatures/mv_3/chandra_s_spitfire.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn spitfire() -> CardIndex {
    card_index("5a0eb270-b142-45da-87a2-2f1c4e25db17")
}

fn shocks() -> Engine<RegistryLookup> {
    let shocks = [index::SHOCK, index::SHOCK];
    kit::game_now(SEED, &[spitfire()], &[index::HILL_GIANT], &shocks, &shocks)
}

/// `caster` casts a Shock at `objects` and `players`.
fn shock(
    e: &mut Engine<RegistryLookup>,
    caster: PlayerId,
    objects: &[ObjectId],
    players: &[PlayerId],
) {
    if caster == P1 {
        kit::pass_once(e);
    }
    kit::float(e, caster, &[(ManaColor::Red, 1)]);
    kit::cast_at(e, caster, index::SHOCK, objects, players);
}

#[test]
fn each_burn_at_an_opponent_adds_three_until_end_of_turn() {
    let mut e = shocks();
    let bird = kit::obj(&e, P0, spitfire());
    assert_eq!(pt(&e, bird), (1, 3));
    shock(&mut e, P0, &[], &[P1]);
    assert_eq!(pt(&e, bird), (4, 3));
    shock(&mut e, P0, &[], &[P1]);
    assert_eq!((pt(&e, bird), kit::life(&e, P1)), ((7, 3), 16));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(pt(&e, bird), (1, 3));
}

#[test]
fn any_source_counts_but_only_damage_to_an_opponent() {
    let mut e = shocks();
    let bird = kit::obj(&e, P0, spitfire());
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    shock(&mut e, P0, &[], &[P0]);
    assert_eq!((pt(&e, bird), kit::life(&e, P0)), ((1, 3), 18));
    shock(&mut e, P0, &[giant], &[]);
    assert_eq!((pt(&e, bird), kit::damage_on(&e, giant)), ((1, 3), 2));
    // The opponent's own source, at the opponent.
    shock(&mut e, P1, &[], &[P1]);
    assert_eq!((pt(&e, bird), kit::life(&e, P1)), ((4, 3), 18));
}

#[test]
fn its_own_combat_damage_is_not_noncombat_damage() {
    let mut e = shocks();
    let bird = kit::obj(&e, P0, spitfire());
    kit::attack(&mut e, &[bird]);
    kit::through_combat(&mut e);
    assert_eq!((pt(&e, bird), kit::life(&e, P1)), ((1, 3), 19));
}
