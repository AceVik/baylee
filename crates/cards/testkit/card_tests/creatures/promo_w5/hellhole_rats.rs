//! `dis/hellhole_rats.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn hellhole_rats() -> CardIndex {
    card_index("7491e0bf-8335-44e4-8e05-b9a737a0f2e7")
}

/// Haste; on ETB target player discards a card and takes damage equal to its mana value.
#[test]
fn hellhole_rats_has_haste_and_deals_discarded_cards_mana_value() {
    let mut e = lk::game(SEED, &[], &[], &[hellhole_rats()], &[craw_wurm()]);
    let wurm = in_hand(&e, lk::P1, craw_wurm()).expect("Craw Wurm in P1 hand");

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 2),
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
        ],
    );
    cast_with_floating(&mut e, lk::P0, hellhole_rats());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![wurm],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    let rats = lk::obj(&e, lk::P0, hellhole_rats());
    assert!(in_graveyard(&e, lk::P1, craw_wurm()).is_some());
    assert_eq!(lk::life(&e, lk::P1), 14, "Craw Wurm has mana value 6");

    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&rats), "Hellhole Rats has haste");
}
