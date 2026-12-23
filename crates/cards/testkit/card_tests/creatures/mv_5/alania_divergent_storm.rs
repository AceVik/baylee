//! Alania, Divergent Storm: the first instant of a turn, copied for a card.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("63d50d5e-56de-44c4-b906-b2a21a56e3f3")
}

/// "Whenever you cast a spell, if it's the first instant spell, the first
/// sorcery spell, or the first Otter spell other than Alania you've cast this
/// turn, you may have target opponent draw a card. If you do, copy that
/// spell."
#[test]
fn the_first_instant_and_the_first_sorcery_are_copied() {
    let (bolt, nectar) = (index::LIGHTNING_BOLT, index::SACRED_NECTAR);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt, bolt, nectar], &[]);
    let cards = kit::cards_in_hand(&e, P1);
    let lives = |e: &Engine<RegistryLookup>| kit::life(e, P0) + kit::life(e, P1);
    let cast = |e: &mut Engine<RegistryLookup>, c, mana: &[(ManaColor, u32)]| {
        kit::float(e, P0, mana);
        cast_with_floating(e, P0, c);
        if matches!(e.pending(), Pending::ChooseTargets { .. }) {
            kit::aim(e, &[], &[P1]);
        }
        kit::resolve_with(e, &[]);
    };
    cast(&mut e, bolt, &[(ManaColor::Red, 1)]);
    assert_eq!(lives(&e), 40 - 6, "the Bolt and its copy");
    assert_eq!(kit::cards_in_hand(&e, P1), cards + 1);
    cast(&mut e, bolt, &[(ManaColor::Red, 1)]);
    assert_eq!(lives(&e), 40 - 9, "the second instant is not copied");
    assert_eq!(kit::cards_in_hand(&e, P1), cards + 1);
    cast(
        &mut e,
        nectar,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    assert_eq!(lives(&e), 40 - 9 + 8, "the first sorcery is");
    assert_eq!(kit::cards_in_hand(&e, P1), cards + 2);
}
