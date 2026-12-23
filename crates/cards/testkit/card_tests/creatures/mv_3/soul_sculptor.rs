//! Soul Sculptor: the target is an enchantment without abilities until
//! anybody casts a creature spell.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d407abd0-69a9-405d-ab69-75b379a45780")
}

#[test]
fn the_sleep_ends_as_a_creature_spell_is_cast() {
    let hand = [index::SHOCK, index::GRIZZLY_BEARS];
    let theirs = [index::SERRA_ANGEL];
    let mut e = kit::game_now(SEED, &[card()], &theirs, &hand, &[]);
    let angel = kit::obj(&e, P1, index::SERRA_ANGEL);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::use_ability(&mut e, P0, card(), 0, &[angel], &[]);
    let types =
        |e: &Engine<RegistryLookup>| e.state().object(angel).unwrap().characteristics().types;
    assert_eq!(types(&e), TypeSet::ENCHANTMENT);
    assert!(!keywords(&e, angel).contains(KeywordSet::FLYING));
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[], &[P1]);
    assert_eq!(
        types(&e),
        TypeSet::ENCHANTMENT,
        "an instant is no creature spell"
    );
    kit::next_main(&mut e, P1);
    kit::next_main(&mut e, P0);
    assert_eq!(types(&e), TypeSet::ENCHANTMENT, "no turn ends it");
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, index::GRIZZLY_BEARS);
    assert!(!stack_is_empty(&e), "the Bears are still a spell");
    assert_eq!(types(&e), TypeSet::CREATURE);
    assert!(keywords(&e, angel).contains(KeywordSet::FLYING));
}
