//! `cards/sets/2006/src/tsp/coral_trickster.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn coral_trickster() -> CardIndex {
    card_index("11a163cc-ade3-4b55-b50e-3b3bf7e1962c")
}

#[test]
fn coral_trickster_turns_face_up_and_optionally_toggles_tap() {
    let mut e = lk::game(
        SEED,
        &[island(), island(), island(), island()],
        &[grizzly_bears()],
        &[coral_trickster()],
        &[],
    );
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(!lk::tapped(&e, bear));

    cast_from_hand(&mut e, lk::P0, coral_trickster());
    let slot = choose_cast_kind(&e, CastModeKind::Disguise);
    e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    lk::settle(&mut e);

    let trickster = lk::obj(&e, lk::P0, coral_trickster());
    assert_eq!(pt(&e, trickster), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: trickster,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bear], &[]);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert_eq!(pt(&e, trickster), (2, 1));
    assert!(lk::tapped(&e, bear));
}

#[test]
fn coral_trickster_may_decline_and_leave_target_unchanged() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[coral_trickster()],
        &[],
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, lk::P0, coral_trickster());
    let slot = choose_cast_kind(&e, CastModeKind::Disguise);
    e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    lk::settle(&mut e);

    let trickster = lk::obj(&e, lk::P0, coral_trickster());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: trickster,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[bear], &[]);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::MayDo,
                ..
            }
        )
    });
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);

    assert!(!lk::tapped(&e, bear));
}
