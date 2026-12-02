//! `cards/creatures/ons/gravel_slinger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn gravel_slinger() -> CardIndex {
    card_index("0aab31b7-7196-4843-b4f1-c15e9e05dd86")
}

/// Gravel Slinger ({3}{W} 1/3 Human Soldier):
/// "{T}: This creature deals 1 damage to target attacking or blocking creature."
/// "Morph {1}{W}"
#[test]
fn gravel_slinger_targets_only_attacking_or_blocking_creature() {
    let mut e = lk::game(
        SEED,
        &[gravel_slinger(), benalish_hero()],
        &[grizzly_bears(), savannah_lions()],
        &[],
        &[],
    );
    let slinger = lk::obj(&e, lk::P0, gravel_slinger());
    let hero = lk::obj(&e, lk::P0, benalish_hero());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let lions = lk::obj(&e, lk::P1, savannah_lions());

    assert_eq!(pt(&e, slinger), (1, 3));
    assert!(!lk::offered(&e, gravel_slinger(), lk::P0, 0));

    let _ = lk::attack(&mut e, &[hero]);
    lk::block(&mut e, &[(bears, hero)]);

    assert!(lk::offered(&e, gravel_slinger(), lk::P0, 0));
    activate(&mut e, lk::P0, gravel_slinger(), 0);

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!(
            "expected combat creature target prompt, got {:?}",
            e.pending()
        );
    };
    assert!(options.contains(&hero));
    assert!(options.contains(&bears));
    assert!(!options.contains(&lions));
    assert!(!options.contains(&slinger));

    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
    lk::through_combat(&mut e);

    assert!(lk::tapped(&e, slinger));
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
}

#[test]
fn gravel_slinger_morph_turns_face_up() {
    let mut e = lk::game(SEED, &[], &[], &[gravel_slinger()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, gravel_slinger());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let slinger = lk::obj(&e, lk::P0, gravel_slinger());
    assert!(
        e.state()
            .object(slinger)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, slinger), (2, 2));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Colorless, 1)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: slinger,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    assert!(
        !e.state()
            .object(slinger)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, slinger), (1, 3));
}
