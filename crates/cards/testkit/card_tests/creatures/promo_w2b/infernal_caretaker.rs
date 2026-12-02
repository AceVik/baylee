//! `crates/cards/sets/2003/src/lgn/infernal_caretaker.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn infernal_caretaker() -> CardIndex {
    card_index("bd310727-1091-4474-8d9e-ce56f7dac7c1")
}

/// Infernal Caretaker ({3}{B} 2/2 Human Cleric, Morph {3}{B}):
/// "When this creature is turned face up, return all Zombie cards from all
/// graveyards to their owners' hands."
#[test]
fn infernal_caretaker_turns_face_up_and_returns_all_zombies_from_all_graveyards() {
    let mut e = lk::game(
        SEED,
        &[index::SCATHE_ZOMBIES, index::GRIZZLY_BEARS],
        &[index::WALKING_CORPSE, index::HILL_GIANT],
        &[infernal_caretaker()],
        &[],
    );
    let my_zombie = lk::obj(&e, lk::P0, index::SCATHE_ZOMBIES);
    let my_bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let opp_zombie = lk::obj(&e, lk::P1, index::WALKING_CORPSE);
    let opp_giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    bury(&mut e, &[my_zombie, my_bears, opp_zombie, opp_giant]);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, infernal_caretaker());
    if let Pending::ChooseCastMode { options, .. } = e.pending().clone() {
        let morph = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Disguise))
            .expect("morph cast offered");
        e.apply(lk::P0, PlayerAction::ChooseMode(morph)).unwrap();
    }
    lk::settle(&mut e);

    let caretaker = lk::obj(&e, lk::P0, infernal_caretaker());
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 3)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: caretaker,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(pt(&e, caretaker), (2, 2));
    assert!(in_hand(&e, lk::P0, index::SCATHE_ZOMBIES).is_some());
    assert!(in_hand(&e, lk::P1, index::WALKING_CORPSE).is_some());
    assert!(in_graveyard(&e, lk::P0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&e, lk::P1, index::HILL_GIANT).is_some());
}
