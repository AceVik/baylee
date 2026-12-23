//! Rambling Possum: bigger while saddled, and its riders may go home.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4b100e6f-6c19-49d2-b9c4-613d63d42151")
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

/// "You may return any number of creatures that saddled it this turn": the two
/// riders are offered, the third creature is not.
#[test]
fn its_riders_may_go_home() {
    let board = [
        card(),
        index::GRIZZLY_BEARS,
        index::LLANOWAR_ELVES,
        index::HILL_GIANT,
    ];
    let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
    let [possum, bears, elves, _] = board.map(|c| kit::obj(&e, P0, c));
    activate(&mut e, P0, card(), 0);
    kit::choose(&mut e, &[bears, elves]);
    kit::settle(&mut e);
    swing(&mut e, &[possum]);
    let (chooser, mut offered) = kit::card_choice(&mut e);
    let mut riders = vec![bears, elves];
    offered.sort_unstable();
    riders.sort_unstable();
    assert_eq!((chooser, offered), (P0, riders));
    assert_eq!(pt(&e, possum), (4, 5));
    kit::choose(&mut e, &[elves]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, elves), Zone::Hand);
    assert_eq!(kit::zone_of(&e, bears), Zone::Battlefield);
}
