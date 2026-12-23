//! Faith's Shield: one permanent, or at 5 or less life you and everything you
//! control, gains protection from a color.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("dd3cc9e5-b99a-429c-baeb-663a7af70081")
}

/// What player 1's Lightning Bolt may be aimed at now: objects and players.
#[track_caller]
fn bolt_options(e: &mut Engine<RegistryLookup>) -> (Vec<ObjectId>, Vec<PlayerId>) {
    pass_until(
        e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P1),
    );
    kit::float(e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(e, P1, index::LIGHTNING_BOLT);
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending().clone()
    else {
        panic!("the Bolt asks for a target: {:?}", e.pending());
    };
    (options, player_options)
}

/// "Target permanent you control gains protection from the color of your choice
/// until end of turn."
#[test]
fn the_target_alone_is_protected_above_five_life() {
    let (bears, ogre) = (index::GRIZZLY_BEARS, index::GRAY_OGRE);
    let mut e = kit::game_now(
        SEED,
        &[bears, ogre],
        &[],
        &[card()],
        &[index::LIGHTNING_BOLT],
    );
    let (target, other) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, ogre));
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[target], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    kit::settle(&mut e);
    let (objects, players) = bolt_options(&mut e);
    assert_eq!(objects, [other]);
    assert!(players.contains(&P0));
}

/// "Fateful hour — If you have 5 or less life, instead you and each permanent
/// you control gain protection from the color of your choice until end of
/// turn."
#[test]
fn at_five_life_you_and_all_you_control_are_protected() {
    let (bears, ogre) = (index::GRIZZLY_BEARS, index::GRAY_OGRE);
    let mut e = kit::game_now(
        SEED,
        &[bears, ogre],
        &[ogre],
        &[card()],
        &[index::LIGHTNING_BOLT],
    );
    let (target, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, ogre));
    e.dev_state_mut(P0).expect("the harness may set up").players[0].life = 5;
    e.refresh_offer();
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[target], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCastMode { .. })
    });
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, options.len()), (P0, 5), "one of the five colors");
    let red = usize::try_from(options[3].index).unwrap();
    e.apply(P0, PlayerAction::ChooseMode(red)).unwrap();
    kit::settle(&mut e);
    let (objects, players) = bolt_options(&mut e);
    assert_eq!((objects, players), (vec![theirs], vec![P1]));
}
