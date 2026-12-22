//! `cards/enchantments/mv_6/might_makes_right.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn might() -> CardIndex {
    card_index("ec73863f-417b-45d7-a6b7-97a69ce0196a")
}

/// Whether the ability triggers in the combat that comes next: the target
/// question comes before the attackers do.
fn triggers(e: &mut Engine<RegistryLookup>) -> bool {
    pass_until(e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseTargets { .. } | Pending::ChooseAttackers { .. }
        )
    });
    matches!(e.pending(), Pending::ChooseTargets { .. })
}

#[test]
fn the_strongest_creature_borrows_an_opponents_untapped_with_haste_for_the_turn() {
    let mut e = kit::game_now(
        SEED,
        &[might(), index::CRAW_WURM],
        &[index::HILL_GIANT],
        &[],
        &[],
    );
    let wurm = kit::obj(&e, P0, index::CRAW_WURM);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let state = e.dev_state_mut(P1).unwrap();
    state
        .object_mut(giant)
        .unwrap()
        .status
        .insert(Status::TAPPED);
    e.refresh_offer();

    assert!(triggers(&mut e));
    let options = pass_until_targets(&mut e, P0);
    assert_eq!(options, [giant], "only a creature an opponent controls");
    assert!(!options.contains(&wurm));
    kit::aim(&mut e, &[giant], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::obj(&e, P0, index::HILL_GIANT), giant);
    assert!(!kit::tapped(&e, giant), "untapped");
    kit::attack(&mut e, &[giant]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 17, "haste let it attack at once");

    // On the opponent's own turn it is theirs again, and nothing triggers.
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::obj(&e, P1, index::HILL_GIANT), giant);
    assert!(!triggers(&mut e), "combat on your turn only");
}

/// The last pair is no creature of mine against a -1/3, which has the greatest
/// power all the same.
#[test]
fn a_creature_as_strong_across_the_table_keeps_it_from_triggering() {
    for (mine, theirs, expected) in [
        (index::HILL_GIANT, index::GRIZZLY_BEARS, true),
        (index::HILL_GIANT, index::HILL_GIANT, false),
        (index::HILL_GIANT, index::CRAW_WURM, false),
        (might(), index::CHAR_RUMBLER, false),
    ] {
        let mut e = kit::game_now(SEED, &[might(), mine], &[theirs], &[], &[]);
        assert_eq!(triggers(&mut e), expected, "{mine:?} against {theirs:?}");
    }
}

#[test]
fn a_pump_in_response_leaves_the_target_where_it_is() {
    for pumped in [false, true] {
        let mut e = kit::game_now(
            SEED,
            &[might(), index::CRAW_WURM],
            &[index::HILL_GIANT, index::GRIZZLY_BEARS],
            &[],
            &[index::GIANT_GROWTH],
        );
        let giant = kit::obj(&e, P1, index::HILL_GIANT);
        let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
        assert!(triggers(&mut e));
        kit::aim(&mut e, &[bears], &[]);
        if pumped {
            kit::pass_once(&mut e);
            kit::float(&mut e, P1, &[(ManaColor::Green, 1)]);
            cast_with_floating(&mut e, P1, index::GIANT_GROWTH);
            kit::aim(&mut e, &[giant], &[]);
        }
        kit::settle(&mut e);
        assert_eq!(power_of(&e, giant), Some(if pumped { 6 } else { 3 }));
        let holder = if pumped { P1 } else { P0 };
        assert_eq!(kit::obj(&e, holder, index::GRIZZLY_BEARS), bears);
    }
}
