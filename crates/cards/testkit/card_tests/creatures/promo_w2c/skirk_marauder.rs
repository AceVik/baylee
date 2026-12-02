//! `cards/creatures/pal03/skirk_marauder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn skirk_marauder() -> CardIndex {
    card_index("8ba0e831-054a-4e01-92ed-2845bd2fa12f")
}

/// Skirk Marauder ({1}{R} 2/1 Goblin):
/// "Morph {2}{R}"
/// "When this creature is turned face up, it deals 2 damage to any target."
#[test]
fn skirk_marauder_morph_deals_two_damage_to_any_target() {
    let mut e = lk::game(
        SEED,
        &[],
        &[grizzly_bears()],
        &[skirk_marauder(), skirk_marauder()],
        &[],
    );
    let bears = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, skirk_marauder());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let first = lk::obj(&e, lk::P0, skirk_marauder());
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: first,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(pt(&e, first), (2, 1));
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, skirk_marauder());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let second = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|&id| id != first && e.state().object(id).unwrap().controller == lk::P0)
        .unwrap();
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: second,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 18);
}
