//! `cards/creatures/promo_w3/titanic_bulvox.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn titanic_bulvox() -> CardIndex {
    card_index("2cc63297-7eb9-422e-838c-a9260756d689")
}

/// Titanic Bulvox ({6}{G}{G} 7/4 Trample Beast):
/// "Morph {4}{G}{G}{G}"
#[test]
fn titanic_bulvox_morphs_into_7_4_trample_and_tramples_excess_damage() {
    let mut e = lk::game(SEED, &[], &[grizzly_bears()], &[titanic_bulvox()], &[]);
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, titanic_bulvox());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let bulvox = lk::obj(&e, lk::P0, titanic_bulvox());
    assert!(
        e.state()
            .object(bulvox)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, bulvox), (2, 2));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 4), (ManaColor::Green, 3)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: bulvox,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {4}{G}{G}{G} turns Titanic Bulvox face up");

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(
        !e.state()
            .object(bulvox)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, bulvox), (7, 4));
    assert!(keywords(&e, bulvox).contains(KeywordSet::TRAMPLE));

    // Next turn, attack into 2/2 Bear -> 5 excess damage tramples through.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _offer = lk::attack(&mut e, &[bulvox]);
    lk::block(&mut e, &[(opp_bear, bulvox)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, bulvox), Zone::Battlefield);
    assert_eq!(lk::life(&e, lk::P1), 15);
}
