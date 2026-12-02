//! `cards/instants/promo_w1b/through_the_breach.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn through_the_breach() -> CardIndex {
    card_index("c207aaee-0b67-4520-ad02-2c289228be2a")
}

#[test]
fn through_the_breach_puts_creature_with_haste_and_sacrifices_at_end_step() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[through_the_breach(), index::CRAW_WURM, sol_ring()],
        &[],
    );
    let wurm = in_hand(&engine, lk::P0, index::CRAW_WURM).unwrap();
    let ring = in_hand(&engine, lk::P0, sol_ring()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 5)]);
    cast_with_floating(&mut engine, lk::P0, through_the_breach());
    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::YesNo { .. } => lk::yes_no(&mut engine, true),
            Pending::ChooseCards { options, .. } => {
                assert!(options.contains(&wurm));
                assert!(!options.contains(&ring));
                engine
                    .apply(
                        lk::P0,
                        PlayerAction::ChooseObjects {
                            objects: vec![wurm],
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }

    assert!(on_battlefield(&engine, lk::P0, index::CRAW_WURM).is_some());
    assert!(keywords(&engine, wurm).contains(KeywordSet::HASTE));

    // Haste lets Craw Wurm attack on the same turn.
    let _ = lk::attack(&mut engine, &[wurm]);
    lk::block(&mut engine, &[]);
    lk::through_combat(&mut engine);
    assert_eq!(lk::life(&engine, lk::P1), 14);

    // Next end step sacrifices it.
    reach_their_main_phase(&mut engine, lk::P1);
    assert!(on_battlefield(&engine, lk::P0, index::CRAW_WURM).is_none());
    assert!(in_graveyard(&engine, lk::P0, index::CRAW_WURM).is_some());
}

#[test]
fn through_the_breach_splices_onto_arcane_and_stays_in_hand() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            index::REACH_THROUGH_MISTS,
            through_the_breach(),
            grizzly_bears(),
        ],
        &[],
    );
    let breach = in_hand(&engine, lk::P0, through_the_breach()).unwrap();
    let bears = in_hand(&engine, lk::P0, grizzly_bears()).unwrap();

    lk::float(
        &mut engine,
        lk::P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Colorless, 2),
            (ManaColor::Red, 2),
        ],
    );
    cast_with_floating(&mut engine, lk::P0, index::REACH_THROUGH_MISTS);
    let Pending::ChooseCards {
        prompt: ChoicePrompt::Splice,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected Splice prompt");
    };
    assert!(options.contains(&breach));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![breach],
            },
        )
        .unwrap();
    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::ChooseCards {
                prompt: ChoicePrompt::Splice,
                ..
            } => {
                engine
                    .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
                    .unwrap();
            }
            Pending::YesNo { .. } => lk::yes_no(&mut engine, true),
            Pending::ChooseCards { .. } => {
                engine
                    .apply(
                        lk::P0,
                        PlayerAction::ChooseObjects {
                            objects: vec![bears],
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }

    assert!(in_hand(&engine, lk::P0, through_the_breach()).is_some());
    assert!(in_graveyard(&engine, lk::P0, index::REACH_THROUGH_MISTS).is_some());
    assert!(on_battlefield(&engine, lk::P0, grizzly_bears()).is_some());
    assert!(keywords(&engine, bears).contains(KeywordSet::HASTE));

    reach_their_main_phase(&mut engine, lk::P1);
    assert!(in_graveyard(&engine, lk::P0, grizzly_bears()).is_some());
}
