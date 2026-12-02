//! `cards/creatures/ons/battering_craghorn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn battering_craghorn() -> CardIndex {
    card_index("a084bca4-fe72-443e-adf4-ab5456c7e699")
}

/// Battering Craghorn ({2}{R}{R} 3/1 Goat Beast):
/// "First strike"
/// "Morph {1}{R}{R}"
#[test]
fn battering_craghorn_first_strike_kills_blocker_unharmed() {
    let mut e = lk::game(
        SEED,
        &[battering_craghorn()],
        &[grizzly_bears()],
        &[],
        &[],
    );
    let craghorn = lk::obj(&e, lk::P0, battering_craghorn());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, craghorn), (3, 1));
    assert!(keywords(&e, craghorn).contains(KeywordSet::FIRST_STRIKE));

    let _ = lk::attack(&mut e, &[craghorn]);
    lk::block(&mut e, &[(bears, craghorn)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
    assert_eq!(lk::zone_of(&e, craghorn), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, craghorn), 0);
}

#[test]
fn battering_craghorn_morph_turns_face_up_with_first_strike() {
    let mut e = lk::game(SEED, &[], &[], &[battering_craghorn()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, battering_craghorn());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let craghorn = lk::obj(&e, lk::P0, battering_craghorn());
    assert!(
        e.state()
            .object(craghorn)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, craghorn), (2, 2));
    assert!(!keywords(&e, craghorn).contains(KeywordSet::FIRST_STRIKE));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 1)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: craghorn,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    assert!(
        !e.state()
            .object(craghorn)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, craghorn), (3, 1));
    assert!(keywords(&e, craghorn).contains(KeywordSet::FIRST_STRIKE));
}
