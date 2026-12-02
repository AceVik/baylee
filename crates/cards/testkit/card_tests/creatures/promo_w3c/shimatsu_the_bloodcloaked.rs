//! Shimatsu the Bloodcloaked — {3}{R} — Legendary Creature — Demon Spirit (0/0)
//! "As Shimatsu the Bloodcloaked enters, sacrifice any number of permanents.
//!  This creature enters with that many +1/+1 counters on it."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn shimatsu_the_bloodcloaked() -> CardIndex {
    card_index("af24dc1c-6726-4788-8be8-609ee19ad2c8")
}

fn welding_jar() -> CardIndex {
    card_index("e4a6c421-bef1-4360-a2dc-ae9c61d86b2f")
}

#[test]
fn shimatsu_devours_any_permanents_you_control_for_counters_and_dies_at_zero() {
    let mut e = lk::game(
        42,
        &[mountain(), welding_jar(), savannah_lions()],
        &[forest()],
        &[shimatsu_the_bloodcloaked()],
        &[],
    );
    let mtn = lk::obj(&e, lk::P0, mountain());
    let jar = lk::obj(&e, lk::P0, welding_jar());
    let lions = lk::obj(&e, lk::P0, savannah_lions());
    let opp_fst = lk::obj(&e, lk::P1, forest());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, shimatsu_the_bloodcloaked());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        ..
    } = e.pending().clone()
    else {
        panic!("expected permanent sacrifice prompt, got {:?}", e.pending());
    };
    assert_eq!((player, min), (lk::P0, 0));
    assert!(options.contains(&mtn));
    assert!(options.contains(&jar));
    assert!(options.contains(&lions));
    assert!(!options.contains(&opp_fst));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![mtn, jar, lions],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let shimatsu = lk::obj(&e, lk::P0, shimatsu_the_bloodcloaked());
    assert_eq!(counters_on(&e, shimatsu, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, shimatsu), (3, 3));
    assert!(in_graveyard(&e, lk::P0, mountain()).is_some());
    assert!(in_graveyard(&e, lk::P0, welding_jar()).is_some());
    assert!(in_graveyard(&e, lk::P0, savannah_lions()).is_some());

    let mut e2 = lk::game(43, &[plains()], &[], &[shimatsu_the_bloodcloaked()], &[]);
    lk::float(
        &mut e2,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e2, lk::P0, shimatsu_the_bloodcloaked());
    pass_until(&mut e2, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e2.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e2);
    assert!(in_graveyard(&e2, lk::P0, shimatsu_the_bloodcloaked()).is_some());
}
