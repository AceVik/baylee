//! Luxurious Locomotive: a Treasure for each of its crew, crewed once a turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c68c2a98-9a6d-4199-af3a-78eb92beda48")
}

/// Player 0 attacks player 1 with exactly these; nothing has blocked yet.
#[track_caller]
fn swing(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(
        attackers.iter().all(|a| able.contains(a)),
        "they may attack"
    );
    let at = |a: &ObjectId| (*a, Defender::Player(P1));
    let attackers = attackers.iter().map(at).collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

/// Two of the three creatures crew it: two Treasures, and no second crew.
#[test]
fn a_treasure_for_each_of_the_crew() {
    let crew = [index::GRIZZLY_BEARS, index::LLANOWAR_ELVES];
    let board = [card(), crew[0], crew[1], index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
    let train = kit::obj(&e, P0, card());
    let crew = crew.map(|c| kit::obj(&e, P0, c));
    assert!(kit::offered(&e, card(), P0, 0));
    activate(&mut e, P0, card(), 0);
    kit::choose(&mut e, &crew);
    kit::settle(&mut e);
    assert!(!kit::offered(&e, card(), P0, 0), "only once each turn");
    swing(&mut e, &[train]);
    kit::settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 2);
}
