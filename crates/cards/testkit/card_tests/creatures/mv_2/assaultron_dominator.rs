//! Assaultron Dominator: two charges, one for each robot that attacks.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const DOMINATOR: CardIndex = index::ASSAULTRON_DOMINATOR;
const ORNITHOPTER: CardIndex = index::ORNITHOPTER;

fn energy(e: &Engine<RegistryLookup>) -> u16 {
    let counters = e.state().players[0].counters();
    counters
        .into_iter()
        .find_map(|(k, n)| (k == CounterKind::Energy).then_some(n))
        .unwrap_or(0)
}

/// The Dominator was cast, and next turn it attacks beside an Ornithopter:
/// `pay` for each, and counter number `kind` of the three.
fn attacked(pay: bool, kind: usize) -> (Engine<RegistryLookup>, [ObjectId; 2]) {
    let mut e = kit::game_now(SEED, &[ORNITHOPTER], &[], &[DOMINATOR], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::cast_at(&mut e, P0, DOMINATOR, &[], &[]);
    assert_eq!(energy(&e), 2);
    let robots = [kit::obj(&e, P0, DOMINATOR), kit::obj(&e, P0, ORNITHOPTER)];
    kit::next_main(&mut e, P0);
    kit::attackers_offered(&mut e);
    let attackers = robots.map(|a| (a, Defender::Player(P1))).to_vec();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    for _ in 0..40 {
        let (player, action) = match e.pending().clone() {
            Pending::Priority { .. } if e.state().zones.stack_is_empty() => break,
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::YesNo { player, .. } => (player, PlayerAction::YesNo(pay)),
            Pending::ChooseNumber { player, max, .. } => (player, PlayerAction::ChooseNumber(max)),
            Pending::ChooseCastMode { player, .. } => (player, PlayerAction::ChooseMode(kind)),
            Pending::Arrange { player, cards, .. } => {
                (player, PlayerAction::Arrange { piles: vec![cards] })
            }
            other => panic!("unexpected: {other:?}"),
        };
        e.apply(player, action).unwrap();
    }
    (e, robots)
}

/// "Whenever an artifact creature you control attacks, you may pay {E}. If you
/// do, put your choice of a +1/+1, first strike, or trample counter on that
/// creature": on the one that attacked, with its own payment.
#[test]
fn each_attacking_robot_gets_the_chosen_counter() {
    let (e, robots) = attacked(true, 0);
    assert_eq!(energy(&e), 0);
    assert_eq!(robots.map(|r| pt(&e, r)), [(3, 3), (1, 3)]);
    let (e, robots) = attacked(true, 1);
    let first = baylee_cards_dsl::KeywordSet::FIRST_STRIKE;
    assert!(robots.iter().all(|r| keywords(&e, *r).contains(first)));
    let (e, robots) = attacked(true, 2);
    let trample = baylee_cards_dsl::KeywordSet::TRAMPLE;
    assert!(robots.iter().all(|r| keywords(&e, *r).contains(trample)));
}

#[test]
fn who_does_not_pay_gets_nothing() {
    let (e, robots) = attacked(false, 0);
    assert_eq!(energy(&e), 2);
    assert_eq!(robots.map(|r| pt(&e, r)), [(2, 2), (0, 2)]);
}
