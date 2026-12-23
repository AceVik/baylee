//! `cards/creatures/mv_4/wildfire_elemental.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn wildfire() -> CardIndex {
    card_index("76ff6653-f9b9-4bfe-92a9-52bda275b340")
}

fn board() -> Engine<RegistryLookup> {
    kit::game_now(
        SEED,
        &[wildfire(), index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[index::SHOCK, index::SHOCK, index::WIND_DRAKE],
        &[index::SHOCK],
    )
}

/// The power of my Elemental, my Bears and the opponent's Giant.
fn powers(e: &Engine<RegistryLookup>) -> [i16; 3] {
    [
        kit::obj(e, P0, wildfire()),
        kit::obj(e, P0, index::GRIZZLY_BEARS),
        kit::obj(e, P1, index::HILL_GIANT),
    ]
    .map(|id| pt(e, id).0)
}

fn shock(e: &mut Engine<RegistryLookup>, caster: PlayerId, victim: PlayerId) {
    if caster == P1 {
        kit::pass_once(e);
    }
    kit::float(e, caster, &[(ManaColor::Red, 1)]);
    kit::cast_at(e, caster, index::SHOCK, &[], &[victim]);
}

#[test]
fn an_opponent_dealt_noncombat_damage_strengthens_the_creatures_you_control_then() {
    let mut e = board();
    shock(&mut e, P0, P0);
    assert_eq!(powers(&e), [3, 2, 3], "I am not an opponent");
    shock(&mut e, P0, P1);
    assert_eq!(powers(&e), [4, 3, 3]);
    assert_eq!(pt(&e, kit::obj(&e, P0, wildfire())), (4, 3), "+1/+0");
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, index::WIND_DRAKE, &[], &[]);
    let drake = kit::obj(&e, P0, index::WIND_DRAKE);
    assert_eq!(pt(&e, drake), (2, 2), "it came too late");
    // Whoever's source it is.
    shock(&mut e, P1, P1);
    assert_eq!(powers(&e), [5, 4, 3]);
    assert_eq!(pt(&e, drake), (3, 2));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(powers(&e), [3, 2, 3]);
}

#[test]
fn combat_damage_does_not_count() {
    let mut e = board();
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::attack(&mut e, &[bears]);
    kit::through_combat(&mut e);
    assert_eq!((powers(&e), kit::life(&e, P1)), ([3, 2, 3], 18));
}
