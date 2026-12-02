//! `cards/artifacts/.../tamiyo_s_journal.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn tamiyo_s_journal() -> CardIndex {
    card_index("20591a83-7138-4876-b088-035bd3788be3")
}

/// Upkeep creates a Clue artifact token, and `{T}`, Sacrifice three Clues
/// tutors any card from your library into your hand.
#[test]
fn tamiyo_s_journal_investigates_each_upkeep_and_sacrifices_three_clues_to_tutor() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[tamiyo_s_journal()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cycle three of your upkeeps to generate 3 Clue tokens.
    for turn_count in 1_usize..=3 {
        if turn_count > 1 {
            assert!(walk_to_own_main(&mut engine, p1));
        }
        assert!(walk_to_own_main(&mut engine, p0));
        assert_eq!(tokens_of(&engine, p0).len(), turn_count);
    }

    let journal = on_battlefield(&engine, p0, tamiyo_s_journal()).expect("Journal on board");
    let clues = tokens_of(&engine, p0);
    assert_eq!(clues.len(), 3);
    for &clue in &clues {
        assert!(
            engine
                .state()
                .object(clue)
                .unwrap()
                .characteristics()
                .subtypes
                .contains(baylee_core::generated::subtypes::artifact::CLUE)
        );
    }

    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let lib_before = library_size(&engine, p0);

    activate(&mut engine, p0, tamiyo_s_journal(), 1);
    for clue in clues {
        let Pending::ChooseCards {
            prompt, options, ..
        } = engine.pending().clone()
        else {
            panic!("expected Clue sacrifice prompt");
        };
        assert_eq!(prompt, ChoicePrompt::CostSacrifice);
        assert!(options.contains(&clue));
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![clue],
                },
            )
            .unwrap();
    }
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected tutor search prompt");
    };
    let picked = options[0];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![picked],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, journal));
    assert!(tokens_of(&engine, p0).is_empty());
    assert_eq!(engine.state().object(picked).unwrap().zone, Zone::Hand);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
    assert_eq!(library_size(&engine, p0), lib_before - 1);
}
