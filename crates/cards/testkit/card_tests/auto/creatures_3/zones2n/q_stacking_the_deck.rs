//! Q, Stacking the Deck (TRK), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// The slot under which `seat` is offered the ability of the exiled card.
fn granted(e: &Engine<RegistryLookup>, seat: PlayerId, card: ObjectId) -> Option<u32> {
    let Pending::Priority { player, legal } = e.pending() else {
        panic!("a priority, got {:?}", e.pending())
    };
    let slot = legal.abilities.iter().find(|(source, _)| *source == card);
    (*player == seat).then_some(slot?.1)
}

/// "When Q enters, shuffle your library, then exile cards from the top of your
/// library until you exile a nonland card. That nonland card gains 'Exile a card
/// from your hand: Create a copy of this card. You may cast the copy. Activate
/// only during your turn and only if this card is exiled.'"
#[test]
fn q_copies_the_exiled_card_for_a_card_and_its_mana_cost() {
    let hand = [
        index::Q_STACKING_THE_DECK,
        index::STORM_CROW,
        plains(),
        swamp(),
    ];
    let mut e = kit::table_now(SEED, &[(&[], &hand), (&[], &[])]);
    let crow = lk::put_on_top(&mut e, lk::P0, index::STORM_CROW);
    let fuel = [plains(), swamp()].map(|card| in_hand(&e, lk::P0, card).expect("in hand"));
    let library = kit::library(&e, lk::P0).len();
    kit::cast_rich(&mut e, lk::P0, index::Q_STACKING_THE_DECK);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, crow), Zone::Exile);
    assert!(!kit::hidden(&e, crow));
    let exiled = e.state().zones.list(ZoneLocation::Exile(lk::P0)).clone();
    assert_eq!(kit::library(&e, lk::P0).len() + exiled.len(), library);
    let lands = exiled.iter().filter(|id| **id != crow);
    assert!(lands.clone().all(|id| granted(&e, lk::P0, *id).is_none()));

    for (card, take) in [(fuel[0], true), (fuel[1], false)] {
        kit::only_mana(&mut e, lk::P0, &[(ManaColor::Blue, 2)]);
        let ability_index = granted(&e, lk::P0, crow).expect("my turn, a card to exile");
        let source = crow;
        e.apply(
            lk::P0,
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            },
        )
        .expect("it was offered");
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            lk::choose(&mut e, &[card]);
        }
        assert_eq!(lk::zone_of(&e, card), Zone::Exile, "the cost");
        assert_eq!(kit::answer_offer(&mut e, take).0, lk::P0);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, crow), Zone::Exile, "the card stays there");
        let copies = tokens_of(&e, lk::P0);
        assert_eq!(copies.len(), 1, "the one copy that was cast");
        assert_eq!(pt(&e, copies[0]), (1, 2));
        let left = e.state().players[0].mana_pool.total();
        assert_eq!(left, if take { 0 } else { 2 }, "paid, or never cast");
    }
    assert_eq!(granted(&e, lk::P0, crow), None, "no card in hand");

    // Only its owner, only during their turn: a card to exile is in the hand
    // from here on, and in the turn between nobody is offered it.
    lk::next_main(&mut e, lk::P0);
    assert!(granted(&e, lk::P0, crow).is_some(), "a card was drawn");
    for seat in [lk::P1, lk::P0] {
        pass_until(&mut e, |e| {
            e.state().turn.active == lk::P1
                && e.state().turn.phase == Phase::FirstMain
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == seat)
        });
        assert_eq!(granted(&e, seat, crow), None, "{seat:?}, not their turn");
    }
    lk::next_main(&mut e, lk::P0);
    assert!(granted(&e, lk::P0, crow).is_some(), "their turn again");
}
