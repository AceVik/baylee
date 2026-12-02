//! `cards/creatures/ons/blistering_firecat.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn blistering_firecat() -> CardIndex {
    card_index("b3595359-0d40-495e-85da-6a56fbce7357")
}

/// Blistering Firecat ({1}{R}{R}{R} 7/1 Elemental Cat):
/// "Trample, haste"
/// "At the beginning of the end step, sacrifice this creature."
/// "Morph {R}{R}"
#[test]
fn blistering_firecat_attacks_with_haste_and_sacrifices_at_end_step() {
    let mut e = lk::game(SEED, &[], &[], &[blistering_firecat()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 3), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, blistering_firecat());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Normal);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let firecat = lk::obj(&e, lk::P0, blistering_firecat());
    assert_eq!(pt(&e, firecat), (7, 1));
    assert!(keywords(&e, firecat).contains(KeywordSet::HASTE));
    assert!(keywords(&e, firecat).contains(KeywordSet::TRAMPLE));

    let _ = lk::attack(&mut e, &[firecat]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 13);

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![firecat],
        },
    )
    .unwrap();
    reach_their_main_phase(&mut e, lk::P1);

    assert!(in_graveyard(&e, lk::P0, blistering_firecat()).is_some());
}

#[test]
fn blistering_firecat_tramples_over_blocker() {
    let mut e = lk::game(SEED, &[], &[llanowar_elves()], &[blistering_firecat()], &[]);
    let hero = lk::obj(&e, lk::P1, llanowar_elves());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 3), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, blistering_firecat());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Normal);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    let firecat = lk::obj(&e, lk::P0, blistering_firecat());

    let _ = lk::attack(&mut e, &[firecat]);
    lk::block(&mut e, &[(hero, firecat)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, llanowar_elves()).is_some());
    assert_eq!(lk::life(&e, lk::P1), 14);
}

#[test]
fn blistering_firecat_morph_survives_end_step_face_down_then_sacrifices_after_flip() {
    let mut e = lk::game(SEED, &[], &[], &[blistering_firecat()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, blistering_firecat());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let firecat = lk::obj(&e, lk::P0, blistering_firecat());
    assert!(
        e.state()
            .object(firecat)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, firecat), (2, 2));

    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(
        lk::zone_of(&e, firecat),
        Zone::Battlefield,
        "face-down Blistering Firecat has no end-step sacrifice trigger"
    );

    reach_their_main_phase(&mut e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: firecat,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    assert!(
        !e.state()
            .object(firecat)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, firecat), (7, 1));
    assert!(keywords(&e, firecat).contains(KeywordSet::TRAMPLE));

    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![firecat],
        },
    )
    .unwrap();
    reach_their_main_phase(&mut e, lk::P1);
    assert!(in_graveyard(&e, lk::P0, blistering_firecat()).is_some());
}
