//! `cards/creatures/lgn/sootfeather_flock.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sootfeather_flock() -> CardIndex {
    card_index("54a4bde3-c61f-44ea-bd2f-cdbf6a76eefa")
}

/// Sootfeather Flock ({4}{B} 3/2 Bird):
/// "Flying"
/// "Morph {3}{B}"
#[test]
fn sootfeather_flock_flies_and_morphs_face_up() {
    let mut e = lk::game(
        SEED,
        &[sootfeather_flock()],
        &[grizzly_bears(), wind_drake()],
        &[sootfeather_flock()],
        &[],
    );
    let flock = lk::obj(&e, lk::P0, sootfeather_flock());
    let bears = lk::obj(&e, lk::P1, grizzly_bears());
    let drake = lk::obj(&e, lk::P1, wind_drake());

    assert_eq!(pt(&e, flock), (3, 2));
    assert!(keywords(&e, flock).contains(KeywordSet::FLYING));

    let offer = lk::attack(&mut e, &[flock]);
    assert!(!lk::may_block(&offer, bears, flock));
    assert!(lk::may_block(&offer, drake, flock));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, sootfeather_flock());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let morphed = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| id != flock && e.state().object(id).unwrap().controller == lk::P0)
        .unwrap();
    assert_eq!(pt(&e, morphed), (2, 2));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 3)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: morphed,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert_eq!(pt(&e, morphed), (3, 2));
    assert!(keywords(&e, morphed).contains(KeywordSet::FLYING));
}
