//! Vexing Sphinx: it costs one discarded card more each upkeep and gives as
//! many cards back when it dies.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters::AGE;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c2affd47-2404-44b0-a571-e64e948130eb")
}

/// Walks to the question of player 0's next upkeep and pays, or does not.
#[track_caller]
fn pay_or_not(e: &mut Engine<RegistryLookup>, pay: bool) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCastMode { .. }));
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, e.state().turn.active), (P0, P0));
    assert_eq!(options.len(), 2, "{options:?}");
    e.apply(P0, PlayerAction::ChooseMode(usize::from(!pay)))
        .unwrap();
}

/// "Cumulative upkeep—Discard a card. When this creature dies, draw a card
/// for each age counter on it."
#[test]
fn two_upkeeps_discard_three_cards_and_its_death_draws_three() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears; 5], &[]);
    let sphinx = kit::obj(&e, P0, card());
    for paid in 1..=2 {
        pay_or_not(&mut e, true);
        let (asked, options) = kit::card_choice(&mut e);
        assert_eq!(asked, P0);
        kit::choose(&mut e, &options[..paid]);
        kit::settle(&mut e);
        assert_eq!(usize::from(counters_on(&e, sphinx, AGE)), paid);
        assert_eq!(kit::zone_of(&e, sphinx), Zone::Battlefield);
    }
    let graveyard = e.state().zones.list(ZoneLocation::Graveyard(P0)).len();
    assert_eq!(graveyard, 3);

    // The third upkeep is not paid: three counters, three cards.
    pay_or_not(&mut e, false);
    let hand = kit::cards_in_hand(&e, P0);
    assert_eq!(kit::zone_of(&e, sphinx), Zone::Graveyard);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 3);
}
