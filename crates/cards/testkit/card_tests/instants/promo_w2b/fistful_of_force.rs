//! `cards/instants/promo_w2b/fistful_of_force.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn fistful_of_force() -> CardIndex {
    card_index("81641cf1-2dcf-4cd3-ab92-7f5e8e20cb84")
}

#[test]
fn fistful_of_force_clash_win_gives_plus_four_and_trample_until_eot() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[],
        &[fistful_of_force(), index::CRAW_WURM],
        &[forest()],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());
    kit::replace_library(&mut engine, lk::P0, &[index::CRAW_WURM]);
    kit::replace_library(&mut engine, lk::P1, &[forest()]);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P0, fistful_of_force());
    lk::aim(&mut engine, &[bears], &[]);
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

    assert_eq!(pt(&engine, bears), (6, 6));
    assert!(keywords(&engine, bears).contains(KeywordSet::TRAMPLE));

    kit::walk_to_next_own_main(&mut engine, lk::P0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::TRAMPLE));
}

#[test]
fn fistful_of_force_clash_loss_gives_only_plus_two_without_trample() {
    let mut engine = lk::game(
        SEED,
        &[grizzly_bears()],
        &[],
        &[fistful_of_force(), forest()],
        &[index::CRAW_WURM],
    );
    let bears = lk::obj(&engine, lk::P0, grizzly_bears());
    kit::replace_library(&mut engine, lk::P0, &[forest()]);
    kit::replace_library(&mut engine, lk::P1, &[index::CRAW_WURM]);

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P0, fistful_of_force());
    lk::aim(&mut engine, &[bears], &[]);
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

    assert_eq!(pt(&engine, bears), (4, 4));
    assert!(!keywords(&engine, bears).contains(KeywordSet::TRAMPLE));
}
