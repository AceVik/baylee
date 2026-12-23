//! Occult Epiphany, played: a Spirit for each card type among the discarded cards.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("6df1c314-b97b-4bbc-8b7e-a07785347a49")
}

fn spirits_for(discard: &[CardIndex]) -> usize {
    let mut hand = vec![card()];
    hand.extend_from_slice(discard);
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let gone: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Hand(P0))
        .iter()
        .copied()
        .filter(|id| Some(*id) != in_hand(&e, P0, card()))
        .collect();
    assert_eq!(gone.len(), 2);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::announce(&mut e, P0, card(), 0, 2, &[], &[]);
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!(
        (player, offered.len()),
        (P0, 4),
        "two drawn before two are discarded"
    );
    kit::choose(&mut e, &gone);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), 2);
    tokens_of(&e, P0).len()
}

#[test]
fn each_card_type_among_the_discarded_cards_makes_a_spirit() {
    assert_eq!(
        spirits_for(&[ornithopter(), lightning_bolt()]),
        3,
        "artifact, creature, instant"
    );
    assert_eq!(
        spirits_for(&[gray_ogre(), index::HILL_GIANT]),
        1,
        "one type, counted once"
    );
}
