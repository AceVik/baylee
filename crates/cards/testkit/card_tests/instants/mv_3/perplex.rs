//! Perplex: a whole hand for the spell, and transmute.

use super::*;
use baylee_card_testkit::card_tests::cost_kit as pay;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("904f9e0c-cb7f-4611-8bf7-2e408e8ab237")
}

/// P1 casts a Bolt with `hand` beside it, P0 answers with Perplex, and P1 is
/// asked. Answers the Bolt.
fn perplexed(hand: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId) {
    let bolt = lightning_bolt();
    let held: Vec<CardIndex> = std::iter::once(bolt).chain(hand.iter().copied()).collect();
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &held);
    pay::priority_to(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, bolt);
    kit::aim(&mut e, &[], &[P0]);
    let target = on_stack(&e, bolt).unwrap();
    pay::priority_to(&mut e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Black, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[target], &[]);
    let asked = kit::until_asked(&mut e);
    assert_eq!(asked, P1, "the controller of the spell decides");
    (e, target)
}

/// "Counter target spell unless its controller discards their hand."
#[test]
fn the_whole_hand_saves_the_spell() {
    for (yes, life, left) in [(true, 17, 0), (false, 20, 2)] {
        let (mut e, bolt) = perplexed(&[forest(), island()]);
        kit::yes_no(&mut e, yes);
        kit::settle(&mut e);
        assert_eq!(kit::cards_in_hand(&e, P1), left);
        assert_eq!(kit::life(&e, P0), life);
        assert_eq!(kit::zone_of(&e, bolt), Zone::Graveyard);
    }
}

/// A player without a card in hand discards it all the same.
#[test]
fn an_empty_hand_is_discarded_as_well() {
    let (mut e, _) = perplexed(&[]);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 17);
}

/// "Transmute {1}{U}{B}": a card of the same mana value, 3.
#[test]
fn it_transmutes_for_a_card_of_mana_value_three() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let ogre = kit::put_on_top(&mut e, P0, gray_ogre());
    let elf = kit::put_on_top(&mut e, P0, llanowar_elves());
    let me = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Black, 1)]);
    kit::use_ability(&mut e, P0, me, 0, &[]);
    assert_eq!(kit::zone_of(&e, me), Zone::Graveyard, "discarded for it");
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let (_, options) = kit::card_choice(&mut e);
    assert!(options.contains(&ogre) && !options.contains(&elf));
    kit::choose(&mut e, &[ogre]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Hand);
}
