//! Jabari's Influence: the creature that attacked you changes sides.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8930b1ce-80ac-48b6-a368-ccff9fd01d38")
}

/// "Cast this spell only after combat": not in their first main phase, and
/// then only on the attacker.
#[test]
fn the_attacker_changes_sides() {
    let (giant, bears) = (index::HILL_GIANT, index::GRIZZLY_BEARS);
    let mut e = kit::game_now(SEED, &[], &[giant, bears], &[card()], &[]);
    let attacker = kit::obj(&e, P1, giant);
    let mine = |e: &Engine<RegistryLookup>, phase: Phase| {
        e.state().turn.active == P1
            && e.state().turn.phase == phase
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    };
    pass_until(&mut e, |e| mine(e, Phase::FirstMain));
    let white = [(ManaColor::White, 5)];
    kit::float(&mut e, P0, &white);
    assert!(!kit::castable(&e, P0, card()), "before combat");
    kit::attack(&mut e, &[attacker]);
    kit::block(&mut e, &[]);
    pass_until(&mut e, |e| mine(e, Phase::SecondMain));
    kit::float(&mut e, P0, &white);
    assert!(kit::castable(&e, P0, card()));
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen: {:?}", e.pending());
    };
    assert_eq!(options, vec![attacker]);
    kit::aim(&mut e, &[attacker], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::obj(&e, P0, giant), attacker);
    assert_eq!(pt(&e, attacker), (2, 3));
}
