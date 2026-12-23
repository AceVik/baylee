//! Tectonic Giant, played: an attack or an opposing spell, and a choice of two answers.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0e5e46e3-f9af-47cc-a740-bf808d5cb4b1")
}

fn choose_mode(e: &mut Engine<RegistryLookup>, mode: usize) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCastMode { .. }));
    e.apply(P0, PlayerAction::ChooseMode(mode)).unwrap();
}

#[test]
fn an_attack_may_burn_each_opponent() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let giant = kit::obj(&e, P0, card());
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(giant, Defender::Player(P1))],
        },
    )
    .unwrap();
    choose_mode(&mut e, 0);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
}

#[test]
fn an_attack_may_lend_one_of_the_top_two_until_your_next_turn_ends() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[plains(), swamp()], &[]);
    let giant = kit::obj(&e, P0, card());
    let kept = kit::put_on_top(&mut e, P0, plains());
    let other = kit::put_on_top(&mut e, P0, swamp());
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(giant, Defender::Player(P1))],
        },
    )
    .unwrap();
    choose_mode(&mut e, 1);
    let (chooser, mut offer) = kit::card_choice(&mut e);
    offer.sort();
    let mut both = vec![kept, other];
    both.sort();
    assert_eq!((chooser, offer), (P0, both));
    kit::choose(&mut e, &[kept]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, kept), Zone::Exile);
    assert_eq!(kit::zone_of(&e, other), Zone::Exile);
    kit::next_main(&mut e, P0);
    assert!(
        e.apply(P0, PlayerAction::PlayLand { card: other }).is_err(),
        "not the chosen one"
    );
    e.apply(P0, PlayerAction::PlayLand { card: kept })
        .expect("still the end of the next turn");
}

#[test]
fn an_opponents_spell_wakes_it_and_your_own_does_not() {
    let mut e = kit::game_now(
        SEED,
        &[card()],
        &[],
        &[index::GIANT_GROWTH],
        &[index::GIANT_GROWTH],
    );
    let giant = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, index::GIANT_GROWTH, &[giant], &[]);
    assert_eq!(kit::life(&e, P1), 20);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P1)
    });
    kit::float(&mut e, P1, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P1, index::GIANT_GROWTH);
    kit::aim(&mut e, &[giant], &[]);
    choose_mode(&mut e, 0);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
}
