//! `cards/sets/2008/src/ala/tidehollow_sculler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn tidehollow_sculler() -> CardIndex {
    card_index("51b55057-8b14-4277-894b-4813b4f7eb39")
}

#[test]
fn tidehollow_sculler_exiles_chosen_nonland_card_until_it_leaves() {
    let mut e = lk::game(
        SEED,
        &[],
        &[],
        &[tidehollow_sculler(), vindicate()],
        &[plains(), lightning_bolt()],
    );
    let their_plains = in_hand(&e, lk::P1, plains()).unwrap();
    let their_bolt = in_hand(&e, lk::P1, lightning_bolt()).unwrap();

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Black, 1)],
    );
    cast_with_floating(&mut e, lk::P0, tidehollow_sculler());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(!options.contains(&their_plains), "lands excluded");
    assert!(options.contains(&their_bolt));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![their_bolt],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, their_bolt), Zone::Exile);

    let sculler = lk::obj(&e, lk::P0, tidehollow_sculler());
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Black, 2)],
    );
    lk::cast_at(&mut e, lk::P0, vindicate(), &[sculler], &[]);

    assert!(in_graveyard(&e, lk::P0, tidehollow_sculler()).is_some());
    assert!(in_hand(&e, lk::P1, lightning_bolt()).is_some());
}
