//! Molten Collapse: one of two things destroyed, or both once I have
//! descended.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f0d1636e-6f80-44fe-869a-1749ab249815")
}

/// Their Hill Giant, Sol Ring and Icy Manipulator against my Grizzly Bears,
/// which a Lightning Bolt has killed if I `descended`. It is being cast.
fn collapse(descended: bool) -> Engine<RegistryLookup> {
    let (bears, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let theirs = [index::HILL_GIANT, index::SOL_RING, index::ICY_MANIPULATOR];
    let mut e = kit::game_now(SEED, &[bears], &theirs, &[card(), bolt], &[]);
    if descended {
        let mine = kit::obj(&e, P0, bears);
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        kit::cast_at(&mut e, P0, bolt, &[mine], &[]);
    }
    let mana = [(ManaColor::Black, 1), (ManaColor::Red, 1)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, card());
    e
}

/// "Choose one." The second mode destroys only the Sol Ring: Icy Manipulator
/// costs four.
#[test]
fn one_mode_is_all_there_is_without_descending() {
    let mut e = collapse(false);
    let Pending::ChooseCastMode { options, .. } = e.pending() else {
        panic!("which mode: {:?}", e.pending());
    };
    let kinds: Vec<_> = options.iter().map(|o| o.kind).collect();
    assert_eq!(kinds, [CastModeKind::Mode(0), CastModeKind::Mode(1)]);
    e.apply(P0, PlayerAction::ChooseMode(1)).unwrap();
    let ring = kit::obj(&e, P1, index::SOL_RING);
    assert_eq!(aim_at(&mut e, P0, ring), [ring]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
    assert!(on_battlefield(&e, P1, index::HILL_GIANT).is_some());
}

/// "If you descended this turn, you may choose both instead."
#[test]
fn both_once_i_descended() {
    let mut e = collapse(true);
    assert_eq!(choose_modes(&mut e, P0, 0b11).len(), 3, "either, or both");
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let ring = kit::obj(&e, P1, index::SOL_RING);
    aim_at(&mut e, P0, giant);
    aim_at(&mut e, P0, ring);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, ring), Zone::Graveyard);
}
