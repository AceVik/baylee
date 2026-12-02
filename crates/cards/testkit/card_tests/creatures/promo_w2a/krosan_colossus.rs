//! `cards/creatures/promo_w2a/krosan_colossus.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn krosan_colossus() -> CardIndex {
    card_index("703ab192-7e0a-4f02-8381-568ad2d999ca")
}

/// Krosan Colossus ({6}{G}{G}{G} 9/9 Beast):
/// "Morph {6}{G}{G}"
#[test]
fn krosan_colossus_casts_face_down_and_turns_face_up_as_9_9() {
    let mut e = lk::game(SEED, &[], &[], &[krosan_colossus()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut e, lk::P0, krosan_colossus());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let colossus = lk::obj(&e, lk::P0, krosan_colossus());
    assert!(
        e.state()
            .object(colossus)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, colossus), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 8)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: colossus,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {6}{G}{G} turns Krosan Colossus face up");
    assert!(
        !e.state()
            .object(colossus)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, colossus), (9, 9));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[colossus]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 11, "9/9 deals 9 combat damage");
}
