//! `cards/creatures/promo_w2a/thrashing_mudspawn.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn thrashing_mudspawn() -> CardIndex {
    card_index("7f67b8e0-fbbd-48ef-989d-690d44b70304")
}

/// Thrashing Mudspawn ({3}{B}{B} 4/4 Beast):
/// "Whenever this creature is dealt damage, you lose that much life."
/// "Morph {1}{B}{B}"
#[test]
fn thrashing_mudspawn_makes_controller_lose_life_equal_to_damage_dealt() {
    let mut e = lk::game(SEED, &[thrashing_mudspawn()], &[], &[lightning_bolt()], &[]);
    let mudspawn = lk::obj(&e, lk::P0, thrashing_mudspawn());

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[mudspawn], &[]);

    assert_eq!(lk::zone_of(&e, mudspawn), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, mudspawn), 3);
    assert_eq!(
        lk::life(&e, lk::P0),
        17,
        "3 damage to Thrashing Mudspawn cost controller 3 life"
    );
}

#[test]
fn thrashing_mudspawn_morph_casts_face_down_and_turns_face_up_for_1bb() {
    let mut e = lk::game(SEED, &[], &[], &[thrashing_mudspawn()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, lk::P0, thrashing_mudspawn());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let mudspawn = lk::obj(&e, lk::P0, thrashing_mudspawn());
    assert!(
        e.state()
            .object(mudspawn)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, mudspawn), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: mudspawn,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {1}{B}{B} turns face up");
    assert_eq!(pt(&e, mudspawn), (4, 4));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}
