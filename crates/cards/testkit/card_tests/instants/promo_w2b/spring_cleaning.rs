//! `cards/instants/promo_w2b/spring_cleaning.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn spring_cleaning() -> CardIndex {
    card_index("9b3b81cf-f020-4e1e-95c7-db44ca153dc1")
}

#[test]
fn spring_cleaning_clash_win_destroys_all_opponent_enchantments() {
    let mut engine = lk::game(
        SEED,
        &[index::GLORIOUS_ANTHEM],
        &[index::CRUSADE, index::HONOR_OF_THE_PURE],
        &[spring_cleaning(), index::CRAW_WURM],
        &[forest()],
    );
    let crusade = lk::obj(&engine, lk::P1, index::CRUSADE);
    kit::replace_library(&mut engine, lk::P0, &[index::CRAW_WURM]);
    kit::replace_library(&mut engine, lk::P1, &[forest()]);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P0, spring_cleaning());
    lk::aim(&mut engine, &[crusade], &[]);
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

    assert!(in_graveyard(&engine, lk::P1, index::CRUSADE).is_some());
    assert!(in_graveyard(&engine, lk::P1, index::HONOR_OF_THE_PURE).is_some());
    assert!(on_battlefield(&engine, lk::P0, index::GLORIOUS_ANTHEM).is_some());
}

#[test]
fn spring_cleaning_clash_loss_destroys_only_targeted_enchantment() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::CRUSADE, index::HONOR_OF_THE_PURE],
        &[spring_cleaning(), forest()],
        &[index::CRAW_WURM],
    );
    let crusade = lk::obj(&engine, lk::P1, index::CRUSADE);
    kit::replace_library(&mut engine, lk::P0, &[forest()]);
    kit::replace_library(&mut engine, lk::P1, &[index::CRAW_WURM]);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P0, spring_cleaning());
    lk::aim(&mut engine, &[crusade], &[]);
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

    assert!(in_graveyard(&engine, lk::P1, index::CRUSADE).is_some());
    assert!(on_battlefield(&engine, lk::P1, index::HONOR_OF_THE_PURE).is_some());
}
