//! `cards/creatures/mv_1/torch_courier.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

/// What the Courier's ability offers as its target, beside the Bears.
fn offered(revision: u16) -> (Engine<RegistryLookup>, Vec<ObjectId>, [ObjectId; 2]) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[index::TORCH_COURIER, grizzly_bears()],
        &[],
        &[],
        &[],
    );
    let both = [
        lk::obj(&e, lk::P0, index::TORCH_COURIER),
        lk::obj(&e, lk::P0, grizzly_bears()),
    ];
    activate(&mut e, lk::P0, index::TORCH_COURIER, 0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is asked, got {:?}", e.pending());
    };
    (e, options, both)
}

/// "Sacrifice this creature: Another target creature gains haste until end of
/// turn." The Courier is no target of its own ability; the Bears gain haste
/// and lose it with the turn.
#[test]
fn torch_courier_gives_another_creature_haste() {
    let (mut e, options, [courier, bears]) = offered(RULES_REVISION);
    assert_eq!(options, [bears]);
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, courier), Zone::Graveyard);
    assert!(keywords(&e, bears).contains(KeywordSet::HASTE));
    pass_until(&mut e, |e| e.state().turn.active == lk::P1);
    assert!(!keywords(&e, bears).contains(KeywordSet::HASTE));
}

/// Alone it has no target, so the ability is not offered.
#[test]
fn torch_courier_alone_offers_nothing() {
    let e = lk::game_at(RULES_REVISION, SEED, &[index::TORCH_COURIER], &[], &[], &[]);
    assert!(!lk::offered(&e, index::TORCH_COURIER, lk::P0, 0));
}

/// Below rules revision 6 it could be sacrificed for itself.
#[test]
fn torch_courier_was_its_own_target_below_revision_6() {
    let (_, options, [courier, bears]) = offered(5);
    assert!(options.contains(&courier) && options.contains(&bears));
}
