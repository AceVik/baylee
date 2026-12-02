//! `cards/creatures/pscg/soul_collector.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn soul_collector() -> CardIndex {
    card_index("7b7b3a34-13ff-45d4-ad0d-ac4bad9d0581")
}

/// Soul Collector ({3}{B}{B} 3/4 Vampire):
/// "Flying"
/// "Whenever a creature dealt damage by this creature this turn dies, return
/// that card to the battlefield under your control."
/// "Morph {B}{B}{B}"
#[test]
fn soul_collector_steals_damaged_dying_creature_and_morphs() {
    let mut e = lk::game(
        SEED,
        &[soul_collector()],
        &[wind_drake()],
        &[soul_collector()],
        &[],
    );
    let collector = lk::obj(&e, lk::P0, soul_collector());
    let drake = lk::obj(&e, lk::P1, wind_drake());

    assert_eq!(pt(&e, collector), (3, 4));
    assert!(keywords(&e, collector).contains(KeywordSet::FLYING));

    let _ = lk::attack(&mut e, &[collector]);
    lk::block(&mut e, &[(drake, collector)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, drake), Zone::Battlefield);
    assert_eq!(e.state().object(drake).unwrap().controller, lk::P0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, soul_collector());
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
        .find(|&id| {
            id != collector && id != drake && e.state().object(id).unwrap().controller == lk::P0
        })
        .unwrap();
    assert_eq!(pt(&e, morphed), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: morphed,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    assert_eq!(pt(&e, morphed), (3, 4));
    assert!(keywords(&e, morphed).contains(KeywordSet::FLYING));
}
