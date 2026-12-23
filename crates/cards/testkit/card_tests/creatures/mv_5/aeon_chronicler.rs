//! Aeon Chronicler, played: suspended with two counters it draws two cards on its way.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("a1399cb8-f22a-487e-b539-2db47b09a790")
}

#[test]
fn it_is_suspended_at_once_with_x_counters_and_draws_for_each() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let avatar = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 6)]);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: avatar,
            ability_index: 1,
        },
    )
    .unwrap();
    let Pending::ChooseNumber { player, min, .. } = e.pending().clone() else {
        panic!("X is announced, got {:?}", e.pending())
    };
    assert_eq!((player, min), (P0, 1), "X can't be 0");
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    assert!(stack_is_empty(&e), "a special action uses no stack");
    assert!(matches!(e.pending(), Pending::Priority { player, .. } if *player == P0));
    let time = baylee_cards_dsl::CounterKind::Time;
    assert_eq!(kit::zone_of(&e, avatar), Zone::Exile);
    assert_eq!(counters_on(&e, avatar, time), 2);
    let hand = kit::cards_in_hand(&e, P0);
    pass_until(&mut e, |e| {
        counters_on(e, avatar, time) == 1
            && stack_is_empty(e)
            && e.state().turn.phase == Phase::FirstMain
    });
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        hand + 2,
        "a counter and the draw step"
    );
    pass_until(&mut e, |e| {
        kit::zone_of(e, avatar) == Zone::Battlefield && stack_is_empty(e)
    });
    let size = i32::try_from(kit::cards_in_hand(&e, P0)).unwrap();
    assert_eq!(pt(&e, avatar).0 as i32, size);
    assert!(keywords(&e, avatar).contains(baylee_cards_dsl::KeywordSet::HASTE));
}

#[test]
fn it_cannot_be_suspended_when_it_could_not_be_cast() {
    let mut e = kit::game_now(SEED, &[], &[], &[], &[card()]);
    let avatar = in_hand(&e, P1, card()).unwrap();
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    kit::float(&mut e, P1, &[(ManaColor::Blue, 6)]);
    let suspend = PlayerAction::ActivateAbility {
        source: avatar,
        ability_index: 1,
    };
    assert!(
        e.clone().apply(P1, suspend.clone()).is_err(),
        "not on another player's turn"
    );
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 6)]);
    e.apply(P1, suspend).unwrap();
}
