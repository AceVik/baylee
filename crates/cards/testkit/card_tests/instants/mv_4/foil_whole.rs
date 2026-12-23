//! Foil: an Island card and another card discarded instead of the mana cost.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7dde4eb6-e9d7-4259-abc2-3af738e0f00f")
}

/// "You may discard an Island card and another card rather than pay this
/// spell's mana cost. Counter target spell."
#[test]
fn an_island_card_and_another_card_pay_for_it() {
    let bolt = lightning_bolt();
    let mut e = kit::game_now(SEED, &[], &[], &[bolt], &[card(), island(), forest()]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, bolt);
    kit::aim(&mut e, &[], &[P1]);
    let target = on_stack(&e, bolt).unwrap();
    pay::priority_to(&mut e, P1);
    let (isle, wood) = (
        in_hand(&e, P1, island()).unwrap(),
        in_hand(&e, P1, forest()).unwrap(),
    );
    let spell = pay::cast_as(&mut e, P1, card(), CastModeKind::Alternative(0));
    kit::aim(&mut e, &[target], &[]);
    let (_, prompt, count, options) = pay::asked(&e);
    assert_eq!((prompt, count), (ChoicePrompt::CostDiscard, (1, 1)));
    assert_eq!(options, [isle], "the Island card first");
    kit::choose(&mut e, &[isle]);
    let (_, _, _, options) = pay::asked(&e);
    assert_eq!(options, [wood], "another card: neither the Island nor Foil");
    kit::choose(&mut e, &[wood]);
    pay::is_cast(&e, P1, spell);
    assert_eq!(kit::zone_of(&e, isle), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, wood), Zone::Graveyard);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 20);
    assert_eq!(kit::zone_of(&e, target), Zone::Graveyard);
}

/// Two Island cards pay; one Island card alone does not, and neither do two
/// other cards.
#[test]
fn one_card_does_not_pay_for_both() {
    let bolt = lightning_bolt();
    for (hand, enough) in [
        (vec![card(), island(), island()], true),
        (vec![card(), island()], false),
        (vec![card(), forest(), forest()], false),
    ] {
        let mut e = kit::game_now(SEED, &[], &[], &[bolt], &hand);
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P0, bolt);
        kit::aim(&mut e, &[], &[P1]);
        pay::priority_to(&mut e, P1);
        assert_eq!(
            kit::castable(&e, P1, card()),
            enough,
            "{} cards",
            hand.len()
        );
    }
}
