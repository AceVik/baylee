//! `crates/cards/sets/2001/src/ody/famished_ghoul.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn famished_ghoul() -> CardIndex {
    card_index("22c74e4b-b1fe-4a35-acd8-fa4840af3c06")
}

/// Famished Ghoul ({3}{B} 3/2 Zombie):
/// "{1}{B}, Sacrifice this creature: Exile up to two target cards from a single graveyard."
#[test]
fn famished_ghoul_exiles_up_to_two_cards_from_one_graveyard_only() {
    let mut e = lk::game(SEED, &[famished_ghoul()], &[], &[], &[]);
    seed_graveyard(&mut e, lk::P0, 2);
    seed_graveyard(&mut e, lk::P1, 2);
    let p0_gy = e
        .state()
        .zones
        .list(ZoneLocation::Graveyard(lk::P0))
        .clone();
    let p1_gy = e
        .state()
        .zones
        .list(ZoneLocation::Graveyard(lk::P1))
        .clone();

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, famished_ghoul(), 0);

    // With cards in both graveyards, asks which player's graveyard first.
    let Pending::ChoosePlayer { player, options } = e.pending().clone() else {
        panic!("expected graveyard owner choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert!(options.contains(&lk::P0) && options.contains(&lk::P1));
    e.apply(lk::P0, PlayerAction::ChoosePlayer(lk::P1)).unwrap();

    // Target menu contains only P1's graveyard cards, never mixing in P0's.
    let Pending::ChooseTargets {
        options: targets,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("expected graveyard target choice, got {:?}", e.pending());
    };
    assert_eq!((min, max), (0, 2));
    for card in &p1_gy {
        assert!(targets.contains(card));
    }
    for card in &p0_gy {
        assert!(
            !targets.contains(card),
            "must target from a single graveyard"
        );
    }

    lk::aim(&mut e, &p1_gy, &[]);
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, famished_ghoul()).is_none());
    assert!(in_graveyard(&e, lk::P0, famished_ghoul()).is_some());
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P1)).len(),
        0
    );
    assert_eq!(e.state().zones.list(ZoneLocation::Exile(lk::P1)).len(), 2);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(lk::P0)).len(),
        3,
        "P0's two original cards plus sacrificed Famished Ghoul"
    );

    // "Up to two": legal to activate with zero targets when all graveyards are empty.
    let mut e_empty = lk::game(SEED, &[famished_ghoul()], &[], &[], &[]);
    lk::float(
        &mut e_empty,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 1)],
    );
    assert!(lk::offered(&e_empty, famished_ghoul(), lk::P0, 0));
    lk::use_ability(&mut e_empty, lk::P0, famished_ghoul(), 0, &[], &[]);
    assert!(in_graveyard(&e_empty, lk::P0, famished_ghoul()).is_some());
}
