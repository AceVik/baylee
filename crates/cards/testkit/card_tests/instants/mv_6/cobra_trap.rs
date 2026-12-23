//! Cobra Trap, played: cheap only after an opponent's spell destroyed a noncreature
//! permanent of yours.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_card_testkit::card_tests::seats_kit::{priority_of, tokens};
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f3953f48-01c0-4647-9e4a-d70708d01e33")
}

/// Whether player 0 can cast the Trap for {G} after `seat` destroyed `victim`
/// with `spell`.
fn after(seat: PlayerId, spell: CardIndex, victim: CardIndex) -> Engine<RegistryLookup> {
    let mine: &[CardIndex] = &[card(), spell];
    let yours: &[CardIndex] = &[spell];
    let mut e = kit::game_now(SEED, &[victim], &[], mine, yours);
    if seat == P1 {
        kit::next_main(&mut e, P1);
    }
    let victim = kit::obj(&e, P0, victim);
    kit::float(
        &mut e,
        seat,
        &[(ManaColor::White, 2), (ManaColor::Black, 1)],
    );
    kit::cast_at(&mut e, seat, spell, &[victim], &[]);
    assert_eq!(kit::zone_of(&e, victim), Zone::Graveyard);
    priority_of(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    e
}

#[test]
fn an_opponents_disenchant_makes_it_cost_one_green() {
    let mut e = after(P1, index::DISENCHANT, index::SOL_RING);
    assert!(kit::castable(&e, P0, card()));
    cast_with_floating(&mut e, P0, card());
    kit::settle(&mut e);
    assert_eq!(tokens(&e, P0).len(), 4);
    assert!(tokens(&e, P0).iter().all(|&snake| pt(&e, snake) == (1, 1)));
}

#[test]
fn your_own_disenchant_does_not() {
    let e = after(P0, index::DISENCHANT, index::SOL_RING);
    assert!(!kit::castable(&e, P0, card()));
}

#[test]
fn a_destroyed_creature_does_not_not_even_an_artifact_creature() {
    let e = after(P1, index::MURDER, index::GRIZZLY_BEARS);
    assert!(!kit::castable(&e, P0, card()));
    let e = after(P1, index::DISENCHANT, index::ORNITHOPTER);
    assert!(!kit::castable(&e, P0, card()));
}
