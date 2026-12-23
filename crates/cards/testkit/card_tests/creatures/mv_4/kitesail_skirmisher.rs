//! Kitesail Skirmisher: whoever attacks the same player flies along.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("462269c7-ca16-4aa7-bf52-f7fcda25a05b")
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

/// "Another target creature attacking the same player or planeswalker": the
/// Bears beside it, not the Skirmisher and not the Giant at home.
#[test]
fn a_companion_flies_along() {
    let board = [card(), index::GRIZZLY_BEARS, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
    let [own, bears, _] = board.map(|c| kit::obj(&e, P0, c));
    swing(&mut e, &[own, bears]);
    assert_eq!(kit::until_asked(&mut e), P0);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is chosen: {:?}", e.pending());
    };
    assert_eq!(options, vec![bears]);
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    assert!(keywords(&e, bears).contains(KeywordSet::FLYING));
}

/// An attack on a planeswalker of the same player is not on the same thing.
#[test]
fn an_attack_on_a_planeswalker_is_another() {
    let walker = index::JACE_BELEREN;
    let board = [card(), index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &board, &[walker], &[], &[]);
    let [own, bears] = board.map(|c| kit::obj(&e, P0, c));
    let walker = kit::obj(&e, P1, walker);
    kit::attackers_offered(&mut e);
    let attackers = vec![
        (own, Defender::Player(P1)),
        (bears, Defender::Planeswalker(walker)),
    ];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::settle(&mut e);
    assert!(!keywords(&e, bears).contains(KeywordSet::FLYING));
}
