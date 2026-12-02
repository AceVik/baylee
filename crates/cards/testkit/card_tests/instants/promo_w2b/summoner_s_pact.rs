//! `cards/instants/promo_w2b/summoner_s_pact.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn summoner_s_pact() -> CardIndex {
    card_index("782dcbc4-5a11-42f5-b8d9-4572e36d45b3")
}

#[test]
fn summoner_s_pact_searches_green_creature_and_survives_when_upkeep_paid() {
    let mut engine = lk::game(
        SEED,
        &[forest(), forest(), forest(), forest()],
        &[],
        &[summoner_s_pact(), index::CRAW_WURM, gray_ogre(), shock()],
        &[],
    );
    let lib = kit::replace_library(
        &mut engine,
        lk::P0,
        &[index::CRAW_WURM, gray_ogre(), shock()],
    );
    let (wurm_id, ogre_id, shock_id) = (lib[0], lib[1], lib[2]);

    cast_with_floating(&mut engine, lk::P0, summoner_s_pact());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!();
    };
    assert!(options.contains(&wurm_id));
    assert!(!options.contains(&ogre_id), "non-green creature excluded");
    assert!(!options.contains(&shock_id), "noncreature excluded");
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![wurm_id],
            },
        )
        .unwrap();
    lk::settle(&mut engine);
    assert!(in_hand(&engine, lk::P0, index::CRAW_WURM).is_some());
    let cast_turn = engine.state().turn.number;

    pass_until(&mut engine, |e| {
        e.state().turn.number > cast_turn
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    assert_eq!(engine.state().turn.step, Step::Upkeep);
    engine.apply(lk::P0, PlayerAction::YesNo(true)).unwrap();
    if engine.payment_window().is_some() {
        tap_all_mana(&mut engine, lk::P0);
        engine.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    assert!(!engine.state().players[0].has_lost());
}

#[test]
fn summoner_s_pact_declining_upkeep_payment_loses_the_game() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[summoner_s_pact(), index::CRAW_WURM],
        &[],
    );
    let lib = kit::replace_library(&mut engine, lk::P0, &[index::CRAW_WURM]);
    let wurm_id = lib[0];

    cast_with_floating(&mut engine, lk::P0, summoner_s_pact());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![wurm_id],
            },
        )
        .unwrap();
    lk::settle(&mut engine);
    let cast_turn = engine.state().turn.number;

    pass_until(&mut engine, |e| {
        e.state().turn.number > cast_turn
            && matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(lk::P0, PlayerAction::YesNo(false)).unwrap();
    assert!(engine.state().players[0].has_lost());
}
