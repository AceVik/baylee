//! `cards/sorceries/mv_3/furnace_reins.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn reins() -> CardIndex {
    card_index("b623e61a-cdb9-46b0-a443-547be05db877")
}

/// The opponent's tapped Hill Giant, taken with the Reins.
fn take(hand: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId) {
    let mut hand = hand.to_vec();
    hand.push(reins());
    let mut e = kit::game_now(SEED, &[], &[index::HILL_GIANT], &hand, &[]);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let state = e.dev_state_mut(P1).unwrap();
    state
        .object_mut(giant)
        .unwrap()
        .status
        .insert(Status::TAPPED);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, reins(), &[giant], &[]);
    assert_eq!(kit::obj(&e, P0, index::HILL_GIANT), giant);
    assert!(!kit::tapped(&e, giant));
    (e, giant)
}

#[test]
fn the_taken_creature_attacks_at_once_and_its_hit_makes_a_treasure() {
    let (mut e, giant) = take(&[]);
    kit::attack(&mut e, &[giant]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    let made = tokens_of(&e, P0);
    assert_eq!(made.len(), 1);
    let treasure = baylee_core::generated::subtypes::artifact::TREASURE;
    let token = e.state().object(made[0]).unwrap().characteristics();
    assert!(token.subtypes.contains(treasure));

    // Next turn the Giant is its owner's again and has lost the ability.
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::obj(&e, P1, index::HILL_GIANT), giant);
    kit::attack(&mut e, &[giant]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P0), 17);
    assert_eq!((tokens_of(&e, P0).len(), tokens_of(&e, P1).len()), (1, 0));
}

#[test]
fn a_hit_on_a_battle_makes_a_treasure_too() {
    let siege = index::INVASION_OF_BELENON;
    let (mut e, giant) = take(&[siege]);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    kit::cast_at(&mut e, P0, siege, &[], &[]);
    let battle = kit::obj(&e, P0, siege);
    let before = tokens_of(&e, P0).len();
    assert!(kit::attackers_offered(&mut e).contains(&giant));
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(giant, Defender::Battle(battle))],
        },
    )
    .unwrap();
    kit::through_combat(&mut e);
    assert_eq!(counters_on(&e, battle, CounterKind::Defense), 2);
    assert_eq!(tokens_of(&e, P0).len(), before + 1);
}
