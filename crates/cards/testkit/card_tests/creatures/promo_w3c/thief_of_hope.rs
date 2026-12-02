//! Thief of Hope — {2}{B} — Creature — Spirit (2/2)
//! "Whenever you cast a Spirit or Arcane spell, target opponent loses 1 life and
//!  you gain 1 life. Soulshift 2"

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn thief_of_hope() -> CardIndex {
    card_index("d3fa1320-9e95-437a-aa36-102a2722fc42")
}

fn ashen_skin_zubera() -> CardIndex {
    card_index("af9dc302-0345-402f-8e6b-e9706da14bca")
}

fn reach_through_mists() -> CardIndex {
    card_index("c81ca8ff-92f3-481e-82f7-0673b6c74ea0")
}

fn lava_spike() -> CardIndex {
    card_index("2837888c-bfa8-4955-9334-0605ad409f7e")
}

#[test]
fn thief_of_hope_drains_on_your_spirit_or_arcane_casts_and_has_soulshift_2() {
    let mut e = lk::game(
        52,
        &[thief_of_hope()],
        &[],
        &[
            savannah_lions(),
            ashen_skin_zubera(),
            ashen_skin_zubera(),
            reach_through_mists(),
            lightning_bolt(),
            thief_of_hope(),
        ],
        &[lava_spike()],
    );
    let thief = lk::obj(&e, lk::P0, thief_of_hope());
    let gy_zubera = hand_to_graveyard(&mut e, lk::P0, ashen_skin_zubera());
    let gy_thief = hand_to_graveyard(&mut e, lk::P0, thief_of_hope());

    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, lk::P0, savannah_lions());
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, lk::P0), lk::life(&e, lk::P1)), (20, 20));

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, lk::P0, ashen_skin_zubera());
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, lk::P0), lk::life(&e, lk::P1)), (21, 19));

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, lk::P0, reach_through_mists());
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, lk::P0), lk::life(&e, lk::P1)), (22, 18));

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P1, lava_spike(), &[], &[lk::P0]);
    assert_eq!((lk::life(&e, lk::P0), lk::life(&e, lk::P1)), (19, 18));

    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[thief], &[]);
    lk::settle(&mut e);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Soulshift 2 target prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&gy_zubera));
    assert!(!options.contains(&gy_thief));
    lk::aim(&mut e, &[gy_zubera], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert!(in_hand(&e, lk::P0, ashen_skin_zubera()).is_some());
}
