//! `cards/creatures/ons/daru_lancer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn daru_lancer() -> CardIndex {
    card_index("21edfe1a-2c53-44b3-b0d1-3dba8fb3346d")
}

/// Daru Lancer ({4}{W}{W} 3/4 Human Soldier):
/// "First strike"
/// "Morph {2}{W}{W}"
#[test]
fn daru_lancer_first_strike_kills_hill_giant_unharmed() {
    let mut e = lk::game(SEED, &[daru_lancer()], &[index::HILL_GIANT], &[], &[]);
    let lancer = lk::obj(&e, lk::P0, daru_lancer());
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);

    assert_eq!(pt(&e, lancer), (3, 4));
    assert!(keywords(&e, lancer).contains(KeywordSet::FIRST_STRIKE));

    let _ = lk::attack(&mut e, &[lancer]);
    lk::block(&mut e, &[(giant, lancer)]);
    lk::through_combat(&mut e);

    assert!(in_graveyard(&e, lk::P1, index::HILL_GIANT).is_some());
    assert_eq!(lk::zone_of(&e, lancer), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, lancer), 0);
}

#[test]
fn daru_lancer_morph_turns_face_up_with_first_strike() {
    let mut e = lk::game(SEED, &[], &[], &[daru_lancer()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, daru_lancer());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let lancer = lk::obj(&e, lk::P0, daru_lancer());
    assert!(
        e.state()
            .object(lancer)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, lancer), (2, 2));
    assert!(!keywords(&e, lancer).contains(KeywordSet::FIRST_STRIKE));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 2), (ManaColor::Colorless, 2)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: lancer,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    assert!(
        !e.state()
            .object(lancer)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, lancer), (3, 4));
    assert!(keywords(&e, lancer).contains(KeywordSet::FIRST_STRIKE));
}
