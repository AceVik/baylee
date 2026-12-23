//! Dream Halls: a card that shares a color with the spell for its mana cost,
//! for every player.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d901e17f-a5f4-49d9-8a6d-ab771949af24")
}

/// "Rather than pay the mana cost for a spell, its controller may discard a
/// card that shares a color with that spell."
#[test]
fn a_card_of_a_shared_color_pays_for_the_spell() {
    let (angel, elf, bolt) = (serra_angel(), llanowar_elves(), lightning_bolt());
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[angel, index::SAVANNAH_LIONS, elf, plains(), bolt],
        &[],
    );
    let lions = in_hand(&e, P0, index::SAVANNAH_LIONS).unwrap();
    let spell = pay::cast_as(&mut e, P0, angel, CastModeKind::Alternative(0));
    let (player, prompt, count, options) = pay::asked(&e);
    assert_eq!(
        (player, prompt, count),
        (P0, ChoicePrompt::CostDiscard, (1, 1))
    );
    assert_eq!(
        options,
        [lions],
        "neither the green nor the red card, nor a colorless land"
    );
    kit::choose(&mut e, &[lions]);
    pay::is_cast(&e, P0, spell);
    assert_eq!(kit::zone_of(&e, lions), Zone::Graveyard);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, spell), Zone::Battlefield);
    // Nothing shares a color with the elf, and nothing else is left to pay.
    assert!(!kit::castable(&e, P0, elf));
}

/// Its controller is whoever casts the spell: the opponent, on this turn, for
/// an instant. A spell without a color shares none.
#[test]
fn the_opponent_uses_it_as_well_and_a_colorless_spell_does_not() {
    let (bolt, bird) = (lightning_bolt(), index::ORNITHOPTER_OF_PARADISE);
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[bird, lightning_bolt()],
        &[bolt, index::GOBLIN_PIKER],
    );
    assert!(!kit::castable(&e, P0, bird), "colorless");
    pay::priority_to(&mut e, P1);
    let piker = in_hand(&e, P1, index::GOBLIN_PIKER).unwrap();
    assert!(
        !kit::castable(&e, P1, index::GOBLIN_PIKER),
        "a creature on my turn"
    );
    let spell = pay::cast_as(&mut e, P1, bolt, CastModeKind::Alternative(0));
    kit::aim(&mut e, &[], &[P0]);
    kit::choose(&mut e, &[piker]);
    pay::is_cast(&e, P1, spell);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 17);
}

/// It replaces the mana cost alone (CR 118.9d): an X is 0 (CR 107.3b), and
/// what raises the price is still owed.
#[test]
fn x_is_zero_and_a_tax_is_still_owed() {
    let blaze = index::BLAZE;
    let mut e = kit::game_now(
        SEED,
        &[card(), index::THORN_OF_AMETHYST],
        &[],
        &[blaze, lightning_bolt()],
        &[],
    );
    let bolt = in_hand(&e, P0, lightning_bolt()).unwrap();
    assert!(
        !kit::castable(&e, P0, blaze),
        "Thorn of Amethyst asks {{1}} more"
    );
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    let spell = pay::cast_as(&mut e, P0, blaze, CastModeKind::Alternative(0));
    kit::aim(&mut e, &[], &[P1]);
    kit::choose(&mut e, &[bolt]);
    pay::is_cast(&e, P0, spell);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 20, "Blaze for X = 0");
}
