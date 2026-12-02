//! `cards/sets/2006/src/tsp/evil_eye_of_urborg.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn evil_eye_of_urborg() -> CardIndex {
    card_index("752b5a97-e2f7-43c0-b8c8-2c1efbbfbd2a")
}

#[test]
fn evil_eye_of_urborg_stops_non_eyes_from_attacking_and_destroys_blockers() {
    let mut e = lk::game(
        SEED,
        &[evil_eye_of_urborg(), grizzly_bears()],
        &[serra_angel()],
        &[],
        &[],
    );
    let eye = lk::obj(&e, lk::P0, evil_eye_of_urborg());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    let angel = lk::obj(&e, lk::P1, serra_angel());

    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&eye));
    assert!(!able.contains(&bear), "non-Eye creature cannot attack");

    lk::declare(&mut e, &[eye]);
    lk::block(&mut e, &[(angel, eye)]);
    lk::through_combat(&mut e);

    assert!(
        in_graveyard(&e, lk::P1, serra_angel()).is_some(),
        "blocking creature destroyed by BecomesBlockedBy trigger"
    );
    assert!(
        on_battlefield(&e, lk::P0, evil_eye_of_urborg()).is_some(),
        "Evil Eye survives combat because blocker died before combat damage"
    );
}
