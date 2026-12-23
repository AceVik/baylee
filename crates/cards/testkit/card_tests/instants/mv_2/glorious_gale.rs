//! Glorious Gale: counters a creature spell, and the Ring tempts you if it was
//! a legendary one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("858265c2-6415-4938-a6ec-734d53046100")
}

/// Seat 0 casts `creature`, seat 1 answers with the Gale; returns how often
/// the Ring tempted seat 0 and seat 1.
#[track_caller]
fn blown_away(creature: CardIndex, mana: &[(ManaColor, u32)]) -> [u8; 2] {
    let mut e = kit::game_now(SEED, &[], &[], &[creature], &[card()]);
    kit::float(&mut e, P0, mana);
    cast_with_floating(&mut e, P0, creature);
    let spell = on_stack(&e, creature).unwrap();
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P1, card(), &[spell], &[]);
    assert_eq!(kit::zone_of(&e, spell), Zone::Graveyard);
    [0, 1].map(|seat| e.state().players[seat].ring_temptations)
}

/// "Counter target creature spell. If it was a legendary spell, the Ring
/// tempts you."
#[test]
fn only_a_legendary_spell_brings_the_temptation() {
    let isamaru = index::ISAMARU_HOUND_OF_KONDA;
    assert_eq!(blown_away(isamaru, &[(ManaColor::White, 1)]), [0, 1]);
    let bears = index::GRIZZLY_BEARS;
    assert_eq!(blown_away(bears, &[(ManaColor::Green, 2)]), [0, 0]);
}
