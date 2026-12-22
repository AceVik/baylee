//! `cards/sorceries/mv_3/unexpected_request.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The borrowed creature wears the Equipment until the next end step, when
/// it comes off again.
#[test]
fn the_borrowed_creature_drops_the_equipment_at_the_end_step() {
    let spell = index::UNEXPECTED_REQUEST;
    let mut e = kit::game_now(
        SEED,
        &[index::BONESPLITTER],
        &[index::HILL_GIANT],
        &[spell],
        &[],
    );
    let axe = kit::obj(&e, P0, index::BONESPLITTER);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, spell);
    kit::aim(&mut e, &[giant], &[]);
    kit::resolve_with(&mut e, &[axe]);
    let worn_by = |e: &Engine<RegistryLookup>| e.state().object(axe).unwrap().attached_to;
    assert_eq!(e.state().object(giant).unwrap().controller, P0);
    assert!(keywords(&e, giant).contains(KeywordSet::HASTE));
    assert_eq!(worn_by(&e), Some(giant));
    assert_eq!(pt(&e, giant), (5, 3));
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(worn_by(&e), None);
    assert_eq!(e.state().object(giant).unwrap().controller, P1);
}
