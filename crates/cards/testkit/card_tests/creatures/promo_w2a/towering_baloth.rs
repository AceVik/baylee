//! `cards/creatures/promo_w2a/towering_baloth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn towering_baloth() -> CardIndex {
    card_index("3607d700-5a05-4e68-8863-3514c68566ef")
}

/// Towering Baloth ({6}{G}{G} 7/6 Beast):
/// "Morph {6}{G}"
#[test]
fn towering_baloth_casts_face_down_and_turns_face_up_as_7_6() {
    let mut e = lk::game(SEED, &[], &[], &[towering_baloth()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, lk::P0, towering_baloth());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let baloth = lk::obj(&e, lk::P0, towering_baloth());
    assert!(
        e.state()
            .object(baloth)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, baloth), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 7)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: baloth,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {6}{G} turns Towering Baloth face up");
    assert!(
        !e.state()
            .object(baloth)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, baloth), (7, 6));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[baloth]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 13, "7/6 deals 7 combat damage");
}
