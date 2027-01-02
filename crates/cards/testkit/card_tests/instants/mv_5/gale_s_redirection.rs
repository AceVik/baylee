//! `gale_s_redirection.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// The spell leaves the stack for exile, and its card may be cast from there,
/// for mana of any colour or for nothing as the roll says.
#[test]
fn the_exiled_spell_is_castable_from_exile() {
    let gale = card_index("8676f007-bf5f-4312-968c-59f4549f7d51");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[], &[], &[gale, bears], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    let spell = in_hand(&e, P0, bears).unwrap();
    lk::cast_card(&mut e, P0, spell, &[], &[], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 5)]);
    let card = in_hand(&e, P0, gale).unwrap();
    lk::cast_card(&mut e, P0, card, &[], &[spell], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, spell), Zone::Exile);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    lk::cast_card(&mut e, P0, spell, &[], &[], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, spell), Zone::Battlefield);
}
