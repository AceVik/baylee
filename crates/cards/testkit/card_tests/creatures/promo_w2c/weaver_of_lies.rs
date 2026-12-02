//! `cards/creatures/lgn/weaver_of_lies.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn weaver_of_lies() -> CardIndex {
    card_index("bb2fca84-fc19-4c04-b146-1059aa975535")
}

fn sootfeather_flock() -> CardIndex {
    card_index("54a4bde3-c61f-44ea-bd2f-cdbf6a76eefa")
}

fn skirk_marauder() -> CardIndex {
    card_index("8ba0e831-054a-4e01-92ed-2845bd2fa12f")
}

/// Weaver of Lies ({5}{U}{U} 4/4 Beast):
/// "Morph {4}{U}"
/// "When this creature is turned face up, turn any number of target creatures
/// with morph abilities other than this creature face down."
#[test]
fn weaver_of_lies_morph_turns_other_morph_creatures_face_down() {
    let mut e = lk::game(
        SEED,
        &[sootfeather_flock(), grizzly_bears()],
        &[skirk_marauder()],
        &[weaver_of_lies()],
        &[],
    );
    let flock = lk::obj(&e, lk::P0, sootfeather_flock());
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    let marauder = lk::obj(&e, lk::P1, skirk_marauder());

    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, weaver_of_lies());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);
    let weaver = lk::obj(&e, lk::P0, weaver_of_lies());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 4)],
    );
    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: weaver,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();

    let Pending::ChooseTargets {
        options, min, ..
    } = e.pending().clone()
    else {
        panic!("expected morph creature targets, got {:?}", e.pending());
    };
    assert_eq!(min, 0);
    assert!(options.contains(&flock));
    assert!(options.contains(&marauder));
    assert!(!options.contains(&bears));
    assert!(!options.contains(&weaver));

    lk::aim(&mut e, &[flock, marauder], &[]);
    lk::settle(&mut e);

    assert_eq!(pt(&e, weaver), (4, 4));
    assert!(
        e.state()
            .object(flock)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, flock), (2, 2));
    assert!(
        e.state()
            .object(marauder)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, marauder), (2, 2));
    assert!(
        !e.state()
            .object(bears)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
}
