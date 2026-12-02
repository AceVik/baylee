//! `cards/creatures/scg/bonethorn_valesk.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn bonethorn_valesk() -> CardIndex {
    card_index("32bb6d53-3b9e-4f13-a17e-46b564afd366")
}

fn wall_of_deceit() -> CardIndex {
    card_index("73714a40-5e8d-4aea-87fe-5aa0db53d6ff")
}

/// Bonethorn Valesk ({4}{R} 4/2 Beast):
/// "Whenever a permanent is turned face up, this creature deals 1 damage to any target."
#[test]
fn bonethorn_valesk_deals_one_damage_on_face_up_flip() {
    let mut e = lk::game(
        SEED,
        &[bonethorn_valesk()],
        &[benalish_hero()],
        &[wall_of_deceit()],
        &[],
    );
    let valesk = lk::obj(&e, lk::P0, bonethorn_valesk());
    let hero = lk::obj(&e, lk::P1, benalish_hero());
    assert_eq!(pt(&e, valesk), (4, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, wall_of_deceit());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    let wall = lk::obj(&e, lk::P0, wall_of_deceit());

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: wall,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::aim(&mut e, &[hero], &[]);
    lk::settle(&mut e);
    assert!(in_graveyard(&e, lk::P1, benalish_hero()).is_some());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    activate(&mut e, lk::P0, wall_of_deceit(), 0);
    lk::settle(&mut e);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: wall,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 19);
}
