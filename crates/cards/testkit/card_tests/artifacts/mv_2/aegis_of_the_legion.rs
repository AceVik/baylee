//! Aegis of the Legion, played: the bearer's pupil gets its lesson and a shield.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("99eb05eb-11ef-456f-9132-166a0691dd04")
}

#[test]
fn the_pupil_of_the_equipped_creature_gets_a_shield() {
    let mut e = kit::game_now(
        SEED,
        &[card(), gray_ogre(), index::GRIZZLY_BEARS, index::CYLIAN_ELF],
        &[],
        &[],
        &[],
    );
    let [ogre, bears, elf] =
        [gray_ogre(), index::GRIZZLY_BEARS, index::CYLIAN_ELF].map(|c| kit::obj(&e, P0, c));
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 3)]);
    kit::use_ability(&mut e, P0, card(), 3, &[ogre], &[]);
    assert_eq!(pt(&e, ogre), (3, 3));
    kit::attack(&mut e, &[ogre, bears, elf]);
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    let count = |e: &Engine<RegistryLookup>, id| {
        (
            counters_on(e, id, baylee_cards_dsl::CounterKind::P1P1),
            counters_on(e, id, baylee_cards_dsl::CounterKind::Shield),
        )
    };
    assert_eq!(count(&e, bears), (1, 1));
    assert_eq!((count(&e, ogre), count(&e, elf)), ((0, 0), (0, 0)));
}

#[test]
fn another_mentor_s_pupil_gets_no_shield() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::HAMMER_DROPPER, index::GRIZZLY_BEARS],
        &[],
        &[],
        &[],
    );
    let [teacher, bears] =
        [index::HAMMER_DROPPER, index::GRIZZLY_BEARS].map(|c| kit::obj(&e, P0, c));
    kit::attack(&mut e, &[teacher, bears]);
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    assert_eq!(
        counters_on(&e, bears, baylee_cards_dsl::CounterKind::P1P1),
        1
    );
    assert_eq!(
        counters_on(&e, bears, baylee_cards_dsl::CounterKind::Shield),
        0
    );
}
