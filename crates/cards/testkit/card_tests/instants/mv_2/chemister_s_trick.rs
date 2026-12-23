//! Chemister's Trick: one creature, or with overload each creature you don't
//! control, shrinks and has to attack.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("daf22b20-3d87-429c-99fe-2f3d4c6fee24")
}

/// Player 1's first main phase, with player 0 holding priority.
#[track_caller]
fn their_main_phase(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| {
        e.state().turn.active == P1
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
}

/// Whether player 1 may declare exactly these attackers.
fn may_attack_with(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) -> bool {
    pass_until(e, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let at = |a: &ObjectId| (*a, Defender::Player(P0));
    let attackers = attackers.iter().map(at).collect();
    e.apply(P1, PlayerAction::DeclareAttackers { attackers })
        .is_ok()
}

/// "Target creature you don't control gets -2/-0 until end of turn and attacks
/// this turn if able."
#[test]
fn the_target_shrinks_and_has_to_attack() {
    let (ogre, giant) = (index::GRAY_OGRE, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[ogre], &[ogre, giant], &[card()], &[]);
    let (target, other) = (kit::obj(&e, P1, ogre), kit::obj(&e, P1, giant));
    their_main_phase(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Red, 1)]);
    kit::cast_modal(&mut e, P0, card(), 0, 0, &[target], &[]);
    assert_eq!((pt(&e, target), pt(&e, other)), ((0, 2), (3, 3)));
    assert!(
        !may_attack_with(&mut e, &[other]),
        "the target has to attack"
    );
    assert!(
        may_attack_with(&mut e, &[target]),
        "the other may stay home"
    );
}

/// "Overload {3}{U}{R}": each creature you don't control.
#[test]
fn overload_says_it_of_each_creature_you_dont_control() {
    let (ogre, giant) = (index::GRAY_OGRE, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[ogre], &[ogre, giant], &[card()], &[]);
    let mine = kit::obj(&e, P0, ogre);
    let theirs = [kit::obj(&e, P1, ogre), kit::obj(&e, P1, giant)];
    their_main_phase(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Red, 4)]);
    kit::cast_modal(&mut e, P0, card(), 1, 0, &[], &[]);
    assert_eq!((pt(&e, theirs[0]), pt(&e, theirs[1])), ((0, 2), (1, 3)));
    assert_eq!(pt(&e, mine), (2, 2), "not yours");
    assert!(!may_attack_with(&mut e, &theirs[..1]));
    assert!(may_attack_with(&mut e, &theirs));
}
