//! Imperial Mask, played: one for each teammate, and no more from those.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as kit, seats_kit as seats};
use baylee_core::generated::index;
use kit::{P0, P1};
use seats::P2;

fn card() -> CardIndex {
    card_index("e4c92768-00a1-450f-8fca-81b28b353bb6")
}

fn cast(sides: &[u8]) -> Engine<RegistryLookup> {
    let bolt = [index::LIGHTNING_BOLT];
    let mut e = seats::sides(SEED, &[(&[], &[card()]), (&[], &[]), (&[], &bolt)], sides);
    kit::float(&mut e, P0, &[(ManaColor::White, 5)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    e
}

/// Whom player 2 may bolt.
fn bolt_targets(e: &mut Engine<RegistryLookup>) -> Vec<PlayerId> {
    seats::main_of(e, P2);
    kit::float(e, P2, &[(ManaColor::Red, 1)]);
    cast_with_floating(e, P2, index::LIGHTNING_BOLT);
    let Pending::ChooseTargets { player_options, .. } = e.pending() else {
        panic!("a target: {:?}", e.pending());
    };
    player_options.clone()
}

#[test]
fn a_teammate_gets_one_and_its_token_makes_no_other() {
    let mut e = cast(&[1, 1, 2]);
    assert!(seats::tokens(&e, P0).is_empty());
    assert_eq!(seats::tokens(&e, P1).len(), 1);
    assert!(seats::tokens(&e, P2).is_empty());
    assert_eq!(bolt_targets(&mut e), [P2], "both of the team are hexproof");
}

#[test]
fn without_teams_nobody_gets_one() {
    let mut e = cast(&[]);
    for seat in [P0, P1, P2] {
        assert!(seats::tokens(&e, seat).is_empty());
    }
    assert_eq!(bolt_targets(&mut e), [P1, P2]);
}
