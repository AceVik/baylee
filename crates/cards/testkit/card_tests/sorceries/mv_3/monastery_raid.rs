//! Monastery Raid: two cards, or X after an Assassin struck.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const RAID: CardIndex = index::MONASTERY_RAID;
const ASSASSIN: CardIndex = index::ROYAL_ASSASSIN;

fn exiled(e: &Engine<RegistryLookup>) -> Vec<ObjectId> {
    let all = e.state().zones.list(ZoneLocation::Exile(P0)).to_vec();
    all.into_iter()
        .filter(|id| e.state().object(*id).unwrap().owner == P0)
        .collect()
}

fn playable(e: &Engine<RegistryLookup>, card: ObjectId) -> bool {
    let Pending::Priority { player, legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    *player == P0 && legal.lands.contains(&card)
}

/// "Exile the top two cards of your library. … You may play the exiled cards
/// until the end of your next turn."
#[test]
fn two_cards_wait_until_the_end_of_your_next_turn() {
    let mut e = kit::game_now(SEED, &[], &[], &[RAID], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, RAID, &[], &[]);
    let cards = exiled(&e);
    assert_eq!(cards.len(), 2);
    assert!(playable(&e, cards[0]));
    kit::next_main(&mut e, P0);
    assert!(playable(&e, cards[0]) && playable(&e, cards[1]));
    kit::next_main(&mut e, P0);
    assert!(!playable(&e, cards[0]));
}

/// "If this spell's freerunning cost was paid, exile the top X cards of your
/// library instead."
#[test]
fn freerunning_takes_x_cards() {
    let mut e = kit::game_now(SEED, &[ASSASSIN], &[], &[RAID], &[]);
    let assassin = kit::obj(&e, P0, ASSASSIN);
    kit::attack(&mut e, &[assassin]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 19);
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut e, P0, RAID);
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let way = choose_cast_kind(&e, baylee_engine::choice::CastModeKind::Alternative(0));
        e.apply(P0, PlayerAction::ChooseMode(way)).unwrap();
    }
    e.apply(P0, PlayerAction::ChooseNumber(4)).unwrap();
    kit::settle(&mut e);
    assert_eq!((exiled(&e).len(), kit::pool_total(&e, P0)), (4, 0));
}
