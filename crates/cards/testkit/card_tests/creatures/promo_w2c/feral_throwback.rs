//! `cards/creatures/plgn/feral_throwback.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn feral_throwback() -> CardIndex {
    card_index("edb2d86f-d2c6-4230-a37d-b01210a99a32")
}

fn battering_craghorn() -> CardIndex {
    card_index("a084bca4-fe72-443e-adf4-ab5456c7e699")
}

/// Feral Throwback ({4}{G}{G} 3/3 Beast):
/// "Amplify 2"
/// "Provoke"
#[test]
fn feral_throwback_amplifies_only_beasts_and_provokes_tapped_defender() {
    let mut e = lk::game(
        SEED,
        &[],
        &[savannah_lions()],
        &[feral_throwback(), battering_craghorn(), grizzly_bears()],
        &[],
    );
    let craghorn = in_hand(&e, lk::P0, battering_craghorn()).unwrap();
    let bears = in_hand(&e, lk::P0, grizzly_bears()).unwrap();
    let lions = lk::obj(&e, lk::P1, savannah_lions());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, feral_throwback());
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::Amplify,
                ..
            }
        )
    });

    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&craghorn));
    assert!(!options.contains(&bears));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![craghorn],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let throwback = lk::obj(&e, lk::P0, feral_throwback());
    assert_eq!(counters_on(&e, throwback, CounterKind::P1P1), 2);
    assert_eq!(pt(&e, throwback), (5, 5));

    reach_their_main_phase(&mut e, lk::P1);
    let _ = lk::attack(&mut e, &[lions]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, lions));

    reach_their_main_phase(&mut e, lk::P0);
    let offered = lk::attackers_offered(&mut e);
    assert!(offered.contains(&throwback));
    e.apply(
        lk::P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(throwback, Defender::Player(lk::P1))],
        },
    )
    .unwrap();

    lk::aim(&mut e, &[lions], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });

    assert!(!lk::tapped(&e, lions));
    assert!(
        e.apply(lk::P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "provoked creature must block if able"
    );
    lk::block(&mut e, &[(lions, throwback)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, savannah_lions()).is_some());
}
