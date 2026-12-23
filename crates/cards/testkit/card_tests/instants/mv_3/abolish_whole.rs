//! Abolish: a Plains card discarded instead of the mana cost.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d6d7faa8-ecc9-408b-9c46-a0f62c74f567")
}

/// "You may discard a Plains card rather than pay this spell's mana cost."
#[test]
fn a_plains_card_pays_for_it() {
    let ring = index::SOL_RING;
    let mut e = kit::game_now(
        SEED,
        &[],
        &[ring],
        &[card(), plains(), island()],
        &[plains()],
    );
    let target = kit::obj(&e, P1, ring);
    let land = in_hand(&e, P0, plains()).unwrap();
    let spell = pay::cast_as(&mut e, P0, card(), CastModeKind::Alternative(0));
    kit::aim(&mut e, &[target], &[]);
    let (asked, prompt, count, options) = pay::asked(&e);
    assert_eq!(
        (asked, prompt, count),
        (P0, ChoicePrompt::CostDiscard, (1, 1))
    );
    assert_eq!(options, [land], "a Plains card of your hand and no other");
    kit::choose(&mut e, &[land]);
    pay::is_cast(&e, P0, spell);
    assert_eq!(
        kit::zone_of(&e, land),
        Zone::Graveyard,
        "a cost, paid at once"
    );
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, target), Zone::Graveyard);
}

/// Without a Plains card in hand only the mana pays, and a spell with no
/// target is not offered at all.
#[test]
fn without_a_plains_card_it_costs_its_mana() {
    let ring = index::SOL_RING;
    let mut e = kit::game_now(SEED, &[plains()], &[ring], &[card(), island()], &[plains()]);
    assert!(
        !kit::castable(&e, P0, card()),
        "a Plains on the battlefield is no card in hand"
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    let target = kit::obj(&e, P1, ring);
    kit::cast_at(&mut e, P0, card(), &[target], &[]);
    assert_eq!(kit::zone_of(&e, target), Zone::Graveyard);
    assert_eq!(kit::cards_in_hand(&e, P0), 1, "nothing was discarded");

    let e = kit::game_now(SEED, &[], &[], &[card(), plains()], &[]);
    assert!(
        !kit::castable(&e, P0, card()),
        "no artifact and no enchantment"
    );
}

/// Rules revision 5: only the mana cost.
#[test]
fn before_revision_six_only_mana_paid() {
    let ring = index::SOL_RING;
    let e = kit::game_at(5, SEED, &[], &[ring], &[card(), plains()], &[]);
    assert!(!kit::castable(&e, P0, card()));
}
