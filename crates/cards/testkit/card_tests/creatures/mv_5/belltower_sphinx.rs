//! `belltower_sphinx.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever a source deals damage to this creature, that source's controller
/// mills that many cards": also where the source died of the same fight, and
/// where the Sphinx dies of the damage.
#[test]
fn whoever_hurts_it_mills() {
    let sphinx = card_index("b9ed0081-7eda-4ff9-ac2d-bcdc29a22d9f");
    let mut e = lk::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[sphinx],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let (id, bears) = (
        lk::obj(&e, P1, sphinx),
        lk::obj(&e, P0, index::GRIZZLY_BEARS),
    );
    let graveyard = |e: &Engine<RegistryLookup>, seat| {
        e.state().zones.list(ZoneLocation::Graveyard(seat)).len()
    };
    lk::attack(&mut e, &[bears]);
    lk::block(&mut e, &[(id, bears)]);
    lk::through_combat(&mut e);
    assert_eq!(graveyard(&e, P0), 1 + 2, "the bears and two cards");
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[id], &[]);
    assert_eq!(graveyard(&e, P0), 3 + 1 + 3);
    assert_eq!(lk::zone_of(&e, id), Zone::Graveyard);
    assert_eq!(graveyard(&e, P1), 1);
}
