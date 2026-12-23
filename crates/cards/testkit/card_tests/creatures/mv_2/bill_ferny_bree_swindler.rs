//! Bill Ferny: a coin when he is stopped, or three for a horse.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const BILL: CardIndex = index::BILL_FERNY_BREE_SWINDLER;
const HORSE: CardIndex = index::ARMORED_WARHORSE;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

/// Bill attacked, the Bears blocked him, and `mode` was chosen.
fn blocked(mode: usize) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let mut e = kit::game_now(SEED, &[BILL, HORSE], &[BEARS], &[], &[]);
    let [bill, horse] = [BILL, HORSE].map(|c| kit::obj(&e, P0, c));
    let bears = kit::obj(&e, P1, BEARS);
    kit::attack(&mut e, &[bill]);
    kit::block(&mut e, &[(bears, bill)]);
    for _ in 0..40 {
        let (player, action) = match e.pending().clone() {
            Pending::Priority { .. } if e.state().zones.stack_is_empty() => break,
            Pending::Priority { player, .. } => (player, PlayerAction::PassPriority),
            Pending::ChooseCastMode { player, .. } => (player, PlayerAction::ChooseMode(mode)),
            Pending::ChoosePlayer { player, options } => {
                assert_eq!(options, [P1]);
                (player, PlayerAction::ChoosePlayer(P1))
            }
            Pending::ChooseTargets {
                player,
                options,
                player_options,
                ..
            } => {
                let players: Vec<PlayerId> = player_options.into_iter().collect();
                let objects = if players.is_empty() {
                    vec![horse]
                } else {
                    vec![]
                };
                assert!(players.is_empty() || players == [P1]);
                assert!(!options.contains(&bears) && !options.contains(&bill));
                (player, PlayerAction::ChooseTargets { objects, players })
            }
            other => panic!("unexpected: {other:?}"),
        };
        e.apply(player, action).unwrap();
    }
    (e, bill, horse)
}

/// "Create a Treasure token."
#[test]
fn a_treasure_and_the_fight_goes_on() {
    let (mut e, bill, horse) = blocked(0);
    assert_eq!(tokens_of(&e, P0).len(), 1);
    assert_eq!(e.state().object(horse).unwrap().controller, P0);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, bill), Zone::Graveyard);
}

/// "Target opponent gains control of target Horse you control. If they do,
/// remove Bill Ferny from combat and create three Treasure tokens."
#[test]
fn a_horse_buys_him_out() {
    let (mut e, bill, horse) = blocked(1);
    assert_eq!(tokens_of(&e, P0).len(), 3);
    assert_eq!(e.state().object(horse).unwrap().controller, P1);
    kit::through_combat(&mut e);
    assert_eq!(kit::zone_of(&e, bill), Zone::Battlefield);
    assert_eq!(kit::life(&e, P1), 20, "he hits nobody");
    kit::next_main(&mut e, P1);
    assert_eq!(e.state().object(horse).unwrap().controller, P1, "for good");
}
