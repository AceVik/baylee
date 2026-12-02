//! `cards/creatures/ons/callous_oppressor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::subtypes;

fn callous_oppressor() -> CardIndex {
    card_index("de14f6a9-1c62-42e9-b174-3e8b1080e0dc")
}

/// Callous Oppressor ({1}{U}{U} 1/2 Octopus):
/// "You may choose not to untap this creature during your untap step."
/// "As this creature enters, an opponent chooses a creature type."
/// "{T}: Gain control of target creature that isn't of the chosen type for as
/// long as this creature remains tapped."
#[test]
fn callous_oppressor_opponent_chooses_type_and_control_persists_while_left_tapped() {
    let mut e = lk::game(
        SEED,
        &[],
        &[savannah_lions(), grizzly_bears()],
        &[callous_oppressor()],
        &[],
    );
    let lions = lk::obj(&e, lk::P1, savannah_lions());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 2), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, callous_oppressor());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseSubtype { .. })
    });

    let Pending::ChooseSubtype { player, options } = e.pending().clone() else {
        unreachable!("waited for opponent creature type choice");
    };
    assert_eq!(player, lk::P1);
    assert!(options.contains(&subtypes::creature::CAT));
    e.apply(lk::P1, PlayerAction::ChooseSubtype(subtypes::creature::CAT))
        .unwrap();
    lk::settle(&mut e);

    let oppressor = lk::obj(&e, lk::P0, callous_oppressor());
    assert_eq!(pt(&e, oppressor), (1, 2));

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    activate(&mut e, lk::P0, callous_oppressor(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(!options.contains(&lions), "chosen type Cat is excluded");
    assert!(options.contains(&bears));

    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert!(lk::tapped(&e, oppressor));
    assert_eq!(e.state().object(bears).unwrap().controller, lk::P0);

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::LeaveTapped,
                ..
            }
        )
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![oppressor],
        },
    )
    .unwrap();
    reach_their_main_phase(&mut e, lk::P0);

    assert!(lk::tapped(&e, oppressor));
    assert_eq!(
        e.state().object(bears).unwrap().controller,
        lk::P0,
        "control persists while Oppressor stays tapped"
    );

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::LeaveTapped,
                ..
            }
        )
    });
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    reach_their_main_phase(&mut e, lk::P0);

    assert!(!lk::tapped(&e, oppressor));
    assert_eq!(
        e.state().object(bears).unwrap().controller,
        lk::P1,
        "control returns when Oppressor untaps"
    );
}
