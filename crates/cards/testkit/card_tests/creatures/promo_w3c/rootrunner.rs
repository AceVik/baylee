//! Rootrunner — {2}{G}{G} — Creature — Spirit (3/3)
//! "{G}{G}, Sacrifice this creature: Put target land on top of its owner's library.
//!  Soulshift 3"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn rootrunner() -> CardIndex {
    card_index("9c83c32e-798e-40aa-9bb6-6ef5500d273b")
}

fn thief_of_hope() -> CardIndex {
    card_index("d3fa1320-9e95-437a-aa36-102a2722fc42")
}

fn venerable_kumo() -> CardIndex {
    card_index("3910a155-89dc-45fe-98ec-762e8e42f052")
}

#[test]
fn rootrunner_puts_target_land_on_top_of_owners_library() {
    let mut e = lk::game(36, &[rootrunner()], &[island(), grizzly_bears()], &[], &[]);
    let p1_isl = lk::obj(&e, lk::P1, island());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    activate(&mut e, lk::P0, rootrunner(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected land target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&p1_isl));
    assert!(!options.contains(&bears));
    lk::aim(&mut e, &[p1_isl], &[]);
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, rootrunner()).is_some());
    assert!(on_battlefield(&e, lk::P1, island()).is_none());
    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(lk::P1))
            .last()
            .copied(),
        Some(p1_isl)
    );
}

#[test]
fn rootrunner_soulshift_3_returns_spirit_mv_3_or_less_only() {
    let mut e = lk::game(
        37,
        &[rootrunner()],
        &[],
        &[thief_of_hope(), venerable_kumo(), lightning_bolt()],
        &[],
    );
    let runner = lk::obj(&e, lk::P0, rootrunner());
    let thief = hand_to_graveyard(&mut e, lk::P0, thief_of_hope());
    let kumo = hand_to_graveyard(&mut e, lk::P0, venerable_kumo());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[runner], &[]);
    lk::settle(&mut e);

    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Soulshift 3 target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&thief));
    assert!(!options.contains(&kumo));
    lk::aim(&mut e, &[thief], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert!(in_hand(&e, lk::P0, thief_of_hope()).is_some());
    assert!(in_graveyard(&e, lk::P0, venerable_kumo()).is_some());
}
