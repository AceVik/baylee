//! Moira and Teshar: a historic spell lends a permanent card one more turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("445ad01c-c899-424d-8666-ee7bb2a6e535")
}

/// Memnite, an artifact and so historic, brings the Giant back.
#[track_caller]
fn borrowed_giant() -> (Engine<RegistryLookup>, ObjectId) {
    let (memnite, giant) = (index::MEMNITE, index::HILL_GIANT);
    let hand = [memnite, giant, index::FOREST, index::LIGHTNING_BOLT];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let dead = kit::into_graveyard(&mut e, P0, giant);
    kit::into_graveyard(&mut e, P0, index::FOREST);
    cast_with_floating(&mut e, P0, memnite);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a target was expected, got {:?}", e.pending())
    };
    assert_eq!(options.as_slice(), [dead], "a nonland permanent card");
    kit::aim(&mut e, &[dead], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, dead), Zone::Battlefield);
    assert!(keywords(&e, dead).contains(KeywordSet::HASTE));
    (e, dead)
}

/// "Exile it at the beginning of the next end step."
#[test]
fn it_is_exiled_at_the_end_step() {
    let (mut e, giant) = borrowed_giant();
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Battlefield);
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, giant), Zone::Exile);
}

/// "If it would leave the battlefield, exile it instead of putting it anywhere
/// else."
#[test]
fn killed_it_is_exiled_all_the_same() {
    let (mut e, giant) = borrowed_giant();
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[giant], &[]);
    assert_eq!(kit::zone_of(&e, giant), Zone::Exile);
}
