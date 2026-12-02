#[allow(clippy::wildcard_imports)]
use super::*;

fn myr_turbine() -> CardIndex {
    card_index("b9043dcd-234f-4144-80db-1cb903c009ea")
}

fn gold_myr() -> CardIndex {
    card_index("bd6af7b3-b30f-4a65-a18f-8655f778e76a")
}

fn myr_propagator() -> CardIndex {
    card_index("d071e2fc-3be8-4168-afa9-ba34edad18b9")
}

#[test]
fn myr_turbine_makes_myr_token_and_taps_five_myr_to_tutor_myr_creature() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                myr_turbine(),
                gold_myr(),
                gold_myr(),
                gold_myr(),
                gold_myr(),
            ],
        )
        .hand(0, &[myr_propagator(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let turbine = on_battlefield(&engine, p0, myr_turbine()).unwrap();
    let lib_myr = hand_to_library_top(&mut engine, p0, myr_propagator());
    let lib_elves = hand_to_library_top(&mut engine, p0, llanowar_elves());

    // With only 4 Myr, tutor ability is unavailable; ability 0 creates the 5th Myr token.
    assert!(!priority_offer(&engine).abilities.contains(&(turbine, 1)));
    activate(&mut engine, p0, myr_turbine(), 0);
    pass_until(&mut engine, stack_is_empty);

    let token_myr = tokens_of(&engine, p0);
    assert_eq!(token_myr.len(), 1);
    assert_eq!(pt(&engine, token_myr[0]), (1, 1));
    assert!(types(&engine, token_myr[0]).contains(TypeSet::ARTIFACT));
    assert!(types(&engine, token_myr[0]).contains(TypeSet::CREATURE));

    // Next turn: with 5 untapped Myr, tap all 5 + Turbine to put Myr Propagator onto battlefield.
    next_own_main(&mut engine, p0);
    let mut myr_ids = all_on_battlefield(&engine, p0, gold_myr());
    myr_ids.extend(tokens_of(&engine, p0));
    assert_eq!(myr_ids.len(), 5);
    assert!(priority_offer(&engine).abilities.contains(&(turbine, 1)));

    activate(&mut engine, p0, myr_turbine(), 1);
    assert!(matches!(engine.pending(), Pending::ChooseCards { .. }));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: myr_ids.clone(),
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&lib_myr));
    assert!(!options.contains(&lib_elves));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![lib_myr],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, turbine));
    for m in &myr_ids {
        assert!(is_tapped(&engine, *m));
    }
    assert_eq!(on_battlefield(&engine, p0, myr_propagator()), Some(lib_myr));
}
