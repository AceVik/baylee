//! Utopia Sprawl, played: a Forest gives one mana of the chosen color beside its own.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("00d8efa6-a2d9-4249-8da7-b45173675329")
}

#[test]
fn the_enchanted_forest_makes_one_more_of_the_chosen_color() {
    let mut e = kit::game_now(SEED, &[forest(), island()], &[forest()], &[card()], &[]);
    let (mine, plain) = (kit::obj(&e, P0, forest()), kit::obj(&e, P0, island()));
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("an Aura spell targets, got {:?}", e.pending());
    };
    assert!(
        options.contains(&mine) && !options.contains(&plain),
        "Forests"
    );
    assert!(options.contains(&kit::obj(&e, P1, forest())), "anybody's");
    kit::aim(&mut e, &[mine], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    kit::settle(&mut e);
    e.apply(P0, PlayerAction::ActivateManaAbility { source: mine })
        .unwrap();
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Green), 1);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Red), 1);
    assert!(stack_is_empty(&e), "a mana ability (CR 605.1b)");
    e.apply(P0, PlayerAction::ActivateManaAbility { source: plain })
        .unwrap();
    assert_eq!(kit::pool_total(&e, P0), 3, "the Island makes its own alone");
}

/// "Its controller adds": an opponent's Forest pays the opponent.
#[test]
fn on_an_opponents_forest_the_opponent_gets_the_mana() {
    let mut e = kit::game_now(SEED, &[], &[forest()], &[card()], &[]);
    let theirs = kit::obj(&e, P1, forest());
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[theirs], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    kit::settle(&mut e);
    kit::next_main(&mut e, P1);
    e.apply(P1, PlayerAction::ActivateManaAbility { source: theirs })
        .unwrap();
    assert_eq!(kit::pool_of(&e, P1, ManaColor::Blue), 1);
    assert_eq!(kit::pool_total(&e, P0), 0);
}
