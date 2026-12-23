//! Mana Maze: no two spells of a color in a row.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5b6f9d55-eae8-48fd-a1d1-d56939adaf3a")
}

/// "Players can't cast spells that share a color with the spell most recently
/// cast this turn": green after green waits for something of another color.
#[test]
fn a_color_waits_for_another() {
    let (elves, bears) = (index::LLANOWAR_ELVES, index::GRIZZLY_BEARS);
    let hand = [elves, bears, index::MONS_S_GOBLIN_RAIDERS, index::SOL_RING];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let mana = [(ManaColor::Green, 3), (ManaColor::Red, 2)];
    let may_cast_bears = |e: &mut Engine<RegistryLookup>| {
        kit::float(e, P0, &mana);
        kit::castable(e, P0, bears)
    };
    assert!(may_cast_bears(&mut e), "nothing was cast yet");
    kit::cast_at(&mut e, P0, elves, &[], &[]);
    assert!(!may_cast_bears(&mut e), "green after green");
    assert!(kit::castable(&e, P0, index::SOL_RING), "no color at all");
    kit::cast_at(&mut e, P0, index::MONS_S_GOBLIN_RAIDERS, &[], &[]);
    assert!(may_cast_bears(&mut e), "green after red");
}
