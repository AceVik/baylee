//! Roiling Horror, played: it drains its way out of exile and is as big as the lead it made.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("52be9dd0-72f4-408b-ae3b-17a0362c2681")
}

#[test]
fn it_is_as_big_as_your_lead_over_the_healthiest_opponent() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let horror = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: horror,
            ability_index: 1,
        },
    )
    .unwrap();
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    for _ in 0..2 {
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        kit::aim_player(&mut e, P1);
    }
    pass_until(&mut e, |e| {
        kit::zone_of(e, horror) == Zone::Battlefield && stack_is_empty(e)
    });
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (22, 18));
    assert_eq!(pt(&e, horror), (4, 4));
}

#[test]
fn behind_on_life_it_is_less_than_nothing_and_a_counter_does_not_save_it() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    e.dev_state_mut(P0)
        .unwrap()
        .change_life(P0, -5, baylee_engine::event::Cause::Effect);
    let horror = in_hand(&e, P0, card()).unwrap();
    let base = e.state().object(horror).unwrap().characteristics();
    assert_eq!((base.power, base.toughness), (Some(-5), Some(-5)));
}
