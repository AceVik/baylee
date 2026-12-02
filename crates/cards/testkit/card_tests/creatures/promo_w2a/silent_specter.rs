//! `cards/creatures/promo_w2a/silent_specter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn silent_specter() -> CardIndex {
    card_index("49e70569-b0bc-4705-927e-eb1504925210")
}

/// Silent Specter ({4}{B}{B} 4/4 Flying Specter):
/// "Whenever this creature deals combat damage to a player, that player
/// discards two cards."
/// "Morph {3}{B}{B}"
#[test]
fn silent_specter_has_flying_and_makes_damaged_player_discard_two() {
    let mut e = lk::game(
        SEED,
        &[silent_specter()],
        &[],
        &[],
        &[forest(), island(), plains()],
    );
    let specter = lk::obj(&e, lk::P0, silent_specter());
    assert!(keywords(&e, specter).contains(KeywordSet::FLYING));

    let _ = lk::attack(&mut e, &[specter]);
    lk::block(&mut e, &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (lk::P1, 2, 2));
    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: options[..2].to_vec(),
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 16);
    assert_eq!(hand_size(&e, lk::P1), 1, "damaged player discarded two");
}

#[test]
fn silent_specter_morph_casts_face_down_and_turns_face_up_for_3bb() {
    let mut e = lk::game(SEED, &[], &[], &[silent_specter()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, lk::P0, silent_specter());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let specter = lk::obj(&e, lk::P0, silent_specter());
    assert!(
        e.state()
            .object(specter)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, specter), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 5)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: specter,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {3}{B}{B} turns Silent Specter face up");
    assert_eq!(pt(&e, specter), (4, 4));
    assert!(keywords(&e, specter).contains(KeywordSet::FLYING));
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}
