//! `cards/instants/promo_w2b/dismal_failure.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn dismal_failure() -> CardIndex {
    card_index("1feeb881-ebe6-4afb-ba31-3d116d8ab7a1")
}

#[test]
fn dismal_failure_counters_target_spell_and_makes_controller_discard() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[dismal_failure()],
        &[grizzly_bears(), mountain()],
    );
    reach_their_main_phase(&mut engine, lk::P1);

    let p1_mtn = in_hand(&engine, lk::P1, mountain()).unwrap();
    lk::float(&mut engine, lk::P1, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, lk::P1, grizzly_bears());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    let spell = on_stack(&engine, grizzly_bears()).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut engine, lk::P0, dismal_failure());
    lk::aim(&mut engine, &[spell], &[]);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, lk::P1);
    assert!(options.contains(&p1_mtn));
    engine
        .apply(
            lk::P1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_mtn],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, lk::P1));

    assert!(in_graveyard(&engine, lk::P1, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, lk::P1, mountain()).is_some());
    assert!(on_battlefield(&engine, lk::P1, grizzly_bears()).is_none());
}
