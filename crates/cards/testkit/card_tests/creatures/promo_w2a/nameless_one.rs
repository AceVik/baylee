//! `cards/creatures/promo_w2a/nameless_one.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn nameless_one() -> CardIndex {
    card_index("bd8d0498-53f9-484c-a59a-78daca468859")
}

/// Nameless One ({3}{U} */* Wizard Avatar):
/// "Nameless One's power and toughness are each equal to the number of Wizards
/// on the battlefield."
/// "Morph {2}{U}"
#[test]
fn nameless_one_pt_tracks_all_wizards_on_the_battlefield() {
    let mut e = lk::game(
        SEED,
        &[nameless_one(), prodigal_sorcerer(), grizzly_bears()],
        &[index::ELEMENTALIST_ADEPT],
        &[lightning_bolt()],
        &[],
    );
    let nameless = lk::obj(&e, lk::P0, nameless_one());
    let opp_wiz = lk::obj(&e, lk::P1, index::ELEMENTALIST_ADEPT);

    assert_eq!(
        pt(&e, nameless),
        (3, 3),
        "counts itself, Prodigal Sorcerer, and opponent's Elementalist Adept"
    );

    // Removing a Wizard updates Nameless One's P/T dynamically.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[opp_wiz], &[]);
    assert_eq!(pt(&e, nameless), (2, 2));
}

#[test]
fn nameless_one_morph_is_2_2_face_down_and_updates_when_turned_face_up() {
    let mut e = lk::game(SEED, &[], &[], &[nameless_one()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, lk::P0, nameless_one());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let nameless = lk::obj(&e, lk::P0, nameless_one());
    assert!(
        e.state()
            .object(nameless)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, nameless), (2, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: nameless,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {2}{U} turns Nameless One face up");
    assert!(
        !e.state()
            .object(nameless)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(
        pt(&e, nameless),
        (1, 1),
        "sole Wizard on the battlefield is 1/1"
    );
    assert_eq!(lk::pool_total(&e, lk::P0), 0);
}
