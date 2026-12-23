//! Darigaaz Reincarnated: three upkeeps as an egg, then back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c2f42c67-ff88-4248-bfa5-79a18c6473d5")
}
use baylee_cards_dsl::counters;

fn eggs(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    e.state().object(id).unwrap().counters.get(counters::EGG)
}

/// "If Darigaaz would die, instead exile it with three egg counters on it", and
/// at each of its owner's upkeeps one goes, the last one bringing it back.
#[test]
fn it_hatches_at_the_third_upkeep() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let dragon = kit::obj(&e, P0, card());
    kill(&mut e, dragon);
    assert_eq!(
        (kit::zone_of(&e, dragon), eggs(&e, dragon)),
        (Zone::Exile, 3)
    );
    for left in [2, 1] {
        reach_their_main_phase(&mut e, P1);
        assert_eq!(eggs(&e, dragon), left + 1, "not at the opponent's upkeep");
        kit::next_main(&mut e, P0);
        assert_eq!(
            (kit::zone_of(&e, dragon), eggs(&e, dragon)),
            (Zone::Exile, left)
        );
    }
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, dragon), Zone::Battlefield);
    assert_eq!(eggs(&e, dragon), 0);
    kit::attack(&mut e, &[dragon]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 13, "haste, the turn it is back");
}

/// Exiled by anything else it is exiled for good: no counters, no return.
#[test]
fn exiled_any_other_way_it_stays_away() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[swords_to_plowshares()]);
    let dragon = kit::obj(&e, P0, card());
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P1, swords_to_plowshares(), &[dragon], &[]);
    assert_eq!(
        (kit::zone_of(&e, dragon), eggs(&e, dragon)),
        (Zone::Exile, 0)
    );
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, dragon), Zone::Exile);
}
