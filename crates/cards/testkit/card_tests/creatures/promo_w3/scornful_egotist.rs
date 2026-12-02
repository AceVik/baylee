//! `cards/creatures/promo_w3/scornful_egotist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn scornful_egotist() -> CardIndex {
    card_index("455cbf35-f340-4f1f-a331-5b082c9034ec")
}

/// Scornful Egotist ({7}{U} 1/1 Human Wizard):
/// "Morph {U}"
#[test]
fn scornful_egotist_casts_face_down_for_three_and_turns_face_up_for_u() {
    let mut e = lk::game(SEED, &[], &[], &[scornful_egotist()], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, scornful_egotist());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let egotist = lk::obj(&e, lk::P0, scornful_egotist());
    assert!(
        e.state()
            .object(egotist)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, egotist), (2, 2));
    assert_eq!(
        e.state()
            .object(egotist)
            .unwrap()
            .characteristics()
            .mana_value(),
        0,
        "face-down permanent has mana value 0"
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: egotist,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .expect("Morph {U} turns Scornful Egotist face up");

    assert_eq!(lk::pool_total(&e, lk::P0), 0);
    assert!(
        !e.state()
            .object(egotist)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, egotist), (1, 1));
    assert_eq!(
        e.state()
            .object(egotist)
            .unwrap()
            .characteristics()
            .mana_value(),
        8,
        "face-up Scornful Egotist has mana value 8"
    );
}
