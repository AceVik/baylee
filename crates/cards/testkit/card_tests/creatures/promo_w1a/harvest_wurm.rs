//! `cards/creatures/promo_w1a/harvest_wurm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn harvest_wurm() -> CardIndex {
    card_index("cd539212-ef7b-4f78-8d62-c42289aedc51")
}

/// Harvest Wurm ({1}{G} 3/2 Wurm):
/// "When this creature enters, sacrifice it unless you return a basic land card
/// from your graveyard to your hand."
#[test]
fn harvest_wurm_stays_when_returning_a_basic_land_and_ignores_nonbasics() {
    let mut e = lk::game(SEED, &[forest(), badlands()], &[], &[harvest_wurm()], &[]);
    let my_forest = lk::obj(&e, lk::P0, forest());
    let my_badlands = lk::obj(&e, lk::P0, badlands());
    bury(&mut e, &[my_forest, my_badlands]);

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, lk::P0, harvest_wurm());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (0, 1));
    assert_eq!(prompt, ChoicePrompt::FromGraveyard);
    assert_eq!(
        options,
        vec![my_forest],
        "only basic land cards in your graveyard are offered"
    );
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![my_forest],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, harvest_wurm()).is_some());
    assert!(in_hand(&e, lk::P0, forest()).is_some());
    assert!(in_graveyard(&e, lk::P0, badlands()).is_some());
}

#[test]
fn harvest_wurm_is_sacrificed_when_declined_or_when_no_basic_land_is_in_graveyard() {
    // Declining an available basic land sacrifices Harvest Wurm.
    let mut e_decline = lk::game(SEED, &[forest()], &[], &[harvest_wurm()], &[]);
    let my_forest = lk::obj(&e_decline, lk::P0, forest());
    bury(&mut e_decline, &[my_forest]);
    lk::float(&mut e_decline, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e_decline, lk::P0, harvest_wurm());
    pass_until(&mut e_decline, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e_decline
        .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e_decline);
    assert!(in_graveyard(&e_decline, lk::P0, harvest_wurm()).is_some());
    assert!(in_graveyard(&e_decline, lk::P0, forest()).is_some());

    // Only a nonbasic land in the graveyard: sacrificed immediately.
    let mut e_nonbasic = lk::game(SEED, &[badlands()], &[], &[harvest_wurm()], &[]);
    let my_badlands = lk::obj(&e_nonbasic, lk::P0, badlands());
    bury(&mut e_nonbasic, &[my_badlands]);
    lk::float(&mut e_nonbasic, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e_nonbasic, lk::P0, harvest_wurm());
    lk::settle(&mut e_nonbasic);
    assert!(in_graveyard(&e_nonbasic, lk::P0, harvest_wurm()).is_some());
    assert!(in_graveyard(&e_nonbasic, lk::P0, badlands()).is_some());
}
