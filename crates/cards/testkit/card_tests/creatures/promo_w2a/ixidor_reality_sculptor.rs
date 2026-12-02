//! `cards/creatures/promo_w2a/ixidor_reality_sculptor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ixidor_reality_sculptor() -> CardIndex {
    card_index("90b98aa7-c8d0-4853-887c-164f8160c3f3")
}

fn exalted_angel() -> CardIndex {
    card_index("2f6e9ab8-6951-4c5f-bcde-0e96e0fe87f2")
}

/// Ixidor, Reality Sculptor ({3}{U}{U} 3/4 Legendary Human Wizard):
/// "Face-down creatures get +1/+1."
/// "{2}{U}: Turn target face-down creature face up."
#[test]
fn ixidor_buffs_face_down_creatures_and_turns_target_face_up() {
    let mut e = lk::game(
        SEED,
        &[ixidor_reality_sculptor(), grizzly_bears()],
        &[],
        &[exalted_angel()],
        &[],
    );
    let bear = lk::obj(&e, lk::P0, grizzly_bears());

    // Cast Exalted Angel face down as a 2/2 morph.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, lk::P0, exalted_angel());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let angel = lk::obj(&e, lk::P0, exalted_angel());
    assert!(
        e.state()
            .object(angel)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(
        pt(&e, angel),
        (3, 3),
        "Ixidor gives face-down creature +1/+1"
    );
    assert_eq!(pt(&e, bear), (2, 2), "face-up creature is not buffed");

    // Activate Ixidor's {2}{U} ability to turn the face-down Angel face up.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    lk::use_ability(&mut e, lk::P0, ixidor_reality_sculptor(), 1, &[angel], &[]);

    assert!(
        !e.state()
            .object(angel)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, angel), (4, 5), "Exalted Angel is now face up at 4/5");
    assert!(keywords(&e, angel).contains(KeywordSet::FLYING));

    // With no face-down creatures left, Ixidor's activated ability has no legal targets.
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    assert!(!lk::offered(&e, ixidor_reality_sculptor(), lk::P0, 1));
}
