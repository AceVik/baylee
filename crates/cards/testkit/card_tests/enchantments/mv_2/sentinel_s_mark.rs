//! Sentinel's Mark: flash, and lifelink when it comes in your main phase.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ac34bc09-ba8a-4bfb-bc45-e9c3e4d7bdc0")
}

const MANA: [(ManaColor, u32); 1] = [(ManaColor::White, 2)];

/// Whether the enchanted creature has the keywords.
fn has(e: &Engine<RegistryLookup>, id: ObjectId, words: KeywordSet) -> bool {
    keywords(e, id).contains(words)
}

#[test]
fn in_your_main_phase_it_gives_lifelink_for_the_turn() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
    let bears = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &MANA);
    kit::cast_at(&mut e, P0, card(), &[bears], &[]);
    assert_eq!(pt(&e, bears), (3, 4));
    assert!(has(
        &e,
        bears,
        KeywordSet::VIGILANCE.union(KeywordSet::LIFELINK)
    ));
    kit::attack(&mut e, &[bears]);
    kit::through_combat(&mut e);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (23, 17));
    assert!(!kit::tapped(&e, bears));
    reach_their_main_phase(&mut e, P1);
    assert!(has(&e, bears, KeywordSet::VIGILANCE));
    assert!(!has(&e, bears, KeywordSet::LIFELINK), "until end of turn");
}

/// With flash it also comes during combat or in another player's main phase:
/// then without lifelink.
#[test]
fn at_any_other_time_there_is_no_lifelink() {
    let bears = index::GRIZZLY_BEARS;
    for theirs in [false, true] {
        let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
        let bears = kit::obj(&e, P0, bears);
        if theirs {
            reach_their_main_phase(&mut e, P1);
            kit::pass_once(&mut e);
        } else {
            kit::to_step(&mut e, P0, Step::CombatBegin);
        }
        kit::float(&mut e, P0, &MANA);
        kit::cast_at(&mut e, P0, card(), &[bears], &[]);
        assert_eq!(pt(&e, bears), (3, 4));
        assert!(!has(&e, bears, KeywordSet::LIFELINK), "theirs: {theirs}");
    }
}
