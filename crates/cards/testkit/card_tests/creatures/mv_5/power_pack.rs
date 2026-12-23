//! Power Pack: a card out of the graveyard at random, cast an upkeep later.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const PACK: CardIndex = index::POWER_PACK;
const DIVINATION: CardIndex = index::DIVINATION;
const SALVE: CardIndex = index::HEALING_SALVE;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

/// Power Pack hits with these cards in the graveyard, and its trigger resolves.
fn hits(seed: u64, buried: &[CardIndex]) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mut e = kit::game_now(seed, &[PACK], &[], buried, &[]);
    let buried = buried
        .iter()
        .map(|&card| kit::into_graveyard(&mut e, P0, card))
        .collect();
    let pack = kit::obj(&e, P0, PACK);
    kit::attack(&mut e, &[pack]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 16);
    (e, buried)
}

/// "Exile target instant or sorcery card from your graveyard chosen at random.
/// At the beginning of your next upkeep, you may cast that card without paying
/// its mana cost. If that spell would be put into your graveyard, exile it
/// instead."
#[test]
fn the_card_is_cast_at_the_next_upkeep_and_exiled() {
    let (mut e, cards) = hits(SEED, &[DIVINATION, BEARS]);
    assert_eq!(kit::zone_of(&e, cards[0]), Zone::Exile);
    assert_eq!(kit::zone_of(&e, cards[1]), Zone::Graveyard);
    let hand = kit::cards_in_hand(&e, P0);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![cards[0]]));
    assert_eq!(
        (e.state().turn.active, e.state().turn.step),
        (P0, Step::Upkeep)
    );
    kit::choose(&mut e, &[cards[0]]);
    kit::settle(&mut e);
    assert_eq!(e.state().turn.step, Step::Upkeep);
    assert_eq!(kit::cards_in_hand(&e, P0), hand + 2);
    assert_eq!(kit::zone_of(&e, cards[0]), Zone::Exile);
}

/// "You may": a card not cast then stays in exile, and no later upkeep asks.
#[test]
fn a_card_left_there_is_not_offered_again() {
    let (mut e, cards) = hits(SEED, &[DIVINATION]);
    assert_eq!(kit::card_choice(&mut e), (P0, cards.clone()));
    kit::choose(&mut e, &[]);
    kit::next_main(&mut e, P1);
    pass_until(&mut e, |e| {
        assert!(!matches!(e.pending(), Pending::ChooseCards { .. }));
        kit::in_own_main(e, P0)
    });
    assert_eq!(kit::zone_of(&e, cards[0]), Zone::Exile);
}

/// "Chosen at random": nobody is asked, and it is not always the same card.
#[test]
fn chance_picks_the_card() {
    let picked: std::collections::BTreeSet<usize> = (0..12)
        .map(|seed| {
            let (e, cards) = hits(SEED + seed, &[DIVINATION, SALVE]);
            let exiled: Vec<usize> = (0..2)
                .filter(|&n| kit::zone_of(&e, cards[n]) == Zone::Exile)
                .collect();
            assert_eq!(exiled.len(), 1);
            exiled[0]
        })
        .collect();
    assert_eq!(picked.len(), 2);
}
