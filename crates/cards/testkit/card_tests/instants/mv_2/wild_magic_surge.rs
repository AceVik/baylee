//! Wild Magic Surge — {R}{R} — Instant
//! What was destroyed comes back as the next card of its kind.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("41d16975-d6c0-4343-bea2-4f360ead9a1c")
}

/// "Destroy target permanent an opponent controls. Its controller reveals cards
/// from the top of their library until they reveal a permanent card that shares
/// a card type with that permanent. They put that card onto the battlefield and
/// the rest on the bottom of their library in a random order." The Ring and the
/// Bolt are turned over on the way to the Giant.
#[test]
fn a_destroyed_creature_is_replaced_by_the_next_creature() {
    let (bears, ring, bolt, giant) = (
        index::GRIZZLY_BEARS,
        index::SOL_RING,
        index::LIGHTNING_BOLT,
        index::HILL_GIANT,
    );
    let theirs = [giant, bolt, ring];
    let mut e = kit::game_now(SEED, &[bears], &[bears], &[card()], &theirs);
    let [found, spell, artifact] = theirs.map(|c| kit::put_on_top(&mut e, P1, c));
    let (mine, target) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, bears));
    let before = library_size(&e, P1);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a target was expected, got {:?}", e.pending())
    };
    assert!(options.contains(&target) && !options.contains(&mine));
    kit::aim(&mut e, &[target], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, target), Zone::Graveyard);
    assert_eq!(on_battlefield(&e, P1, giant), Some(found));
    assert_eq!(library_size(&e, P1), before - 1);
    let library = e.state().zones.list(ZoneLocation::Library(P1));
    assert!(library[..2].contains(&spell) && library[..2].contains(&artifact));
}
