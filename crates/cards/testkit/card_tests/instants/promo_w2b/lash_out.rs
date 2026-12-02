//! `cards/instants/promo_w2b/lash_out.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::partials_w1b_kit as kit;
use baylee_core::generated::index;

fn lash_out() -> CardIndex {
    card_index("398d57bb-4653-4652-aa42-7cea4317be0a")
}

#[test]
fn lash_out_clash_win_damages_creature_and_controller() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[lash_out(), index::CRAW_WURM],
        &[forest()],
    );
    let giant = lk::obj(&engine, lk::P1, index::HILL_GIANT);
    kit::replace_library(&mut engine, lk::P0, &[index::CRAW_WURM]);
    kit::replace_library(&mut engine, lk::P1, &[forest()]);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut engine, lk::P0, lash_out());
    lk::aim(&mut engine, &[giant], &[]);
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

    assert!(in_graveyard(&engine, lk::P1, index::HILL_GIANT).is_some());
    assert_eq!(lk::life(&engine, lk::P1), 17);
}

#[test]
fn lash_out_clash_loss_damages_only_creature() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[lash_out(), forest()],
        &[index::CRAW_WURM],
    );
    let giant = lk::obj(&engine, lk::P1, index::HILL_GIANT);
    kit::replace_library(&mut engine, lk::P0, &[forest()]);
    kit::replace_library(&mut engine, lk::P1, &[index::CRAW_WURM]);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut engine, lk::P0, lash_out());
    lk::aim(&mut engine, &[giant], &[]);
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

    assert!(in_graveyard(&engine, lk::P1, index::HILL_GIANT).is_some());
    assert_eq!(lk::life(&engine, lk::P1), 20);
}
