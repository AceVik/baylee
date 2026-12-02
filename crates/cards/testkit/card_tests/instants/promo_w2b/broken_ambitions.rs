//! `cards/instants/promo_w2b/broken_ambitions.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn broken_ambitions() -> CardIndex {
    card_index("4a3fba0c-50b1-4139-834e-c8fc8e1315bb")
}

#[test]
fn broken_ambitions_counters_unless_paid_and_clash_win_mills_four() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[broken_ambitions(), index::CRAW_WURM],
        &[
            grizzly_bears(),
            forest(),
            forest(),
            forest(),
            forest(),
            grizzly_bears(),
        ],
    );
    kit::replace_library(&mut engine, lk::P0, &[index::CRAW_WURM]);
    kit::replace_library(
        &mut engine,
        lk::P1,
        &[grizzly_bears(), forest(), forest(), forest(), forest()],
    );
    reach_their_main_phase(&mut engine, lk::P1);

    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P1, grizzly_bears());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let spell = on_stack(&engine, grizzly_bears()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, lk::P0, broken_ambitions());
    engine.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::aim(&mut engine, &[spell], &[]);

    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            _ => break,
        }
    }

    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
    assert_eq!(kit::graveyard_of(&engine, lk::P1).len(), 5);
}

#[test]
fn broken_ambitions_paying_x_prevents_counter_and_clash_loss_does_not_mill() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[broken_ambitions(), forest()],
        &[
            grizzly_bears(),
            index::CRAW_WURM,
            forest(),
            forest(),
            forest(),
        ],
    );
    kit::replace_library(&mut engine, lk::P0, &[forest()]);
    kit::replace_library(
        &mut engine,
        lk::P1,
        &[index::CRAW_WURM, forest(), forest(), forest()],
    );
    reach_their_main_phase(&mut engine, lk::P1);

    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut engine, lk::P1, grizzly_bears());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let spell = on_stack(&engine, grizzly_bears()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, lk::P0, broken_ambitions());
    engine.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::aim(&mut engine, &[spell], &[]);

    loop {
        pass_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
        });
        match engine.pending().clone() {
            Pending::YesNo {
                player,
                prompt: baylee_engine::choice::YesNoPrompt::ClashBottom { .. },
                ..
            } => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            _ => break,
        }
    }

    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_some());
    assert_eq!(kit::graveyard_of(&engine, lk::P1).len(), 0);
}
