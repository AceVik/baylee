//! `crates/cards/sets/2002/src/tor/pitchstone_wall.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn pitchstone_wall() -> CardIndex {
    card_index("da6a9a2e-7bed-46d7-b7dc-18d4a220b81e")
}

/// Pitchstone Wall ({2}{R} 2/5 Wall, Defender):
/// "Whenever you discard a card, you may sacrifice this creature. If you do,
/// return the discarded card from your graveyard to your hand."
#[test]
fn pitchstone_wall_has_defender_and_sacrifices_to_recover_discarded_card() {
    // Accepting sacrifice returns the discarded card to your hand.
    let mut e = lk::game(
        SEED,
        &[pitchstone_wall()],
        &[],
        &[index::RAVEN_S_CRIME, index::GRIZZLY_BEARS, plains()],
        &[],
    );
    let wall = lk::obj(&e, lk::P0, pitchstone_wall());
    let bears = in_hand(&e, lk::P0, index::GRIZZLY_BEARS).unwrap();
    assert!(keywords(&e, wall).contains(KeywordSet::DEFENDER));
    assert_eq!(pt(&e, wall), (2, 5));

    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    lk::announce(&mut e, lk::P0, index::RAVEN_S_CRIME, 0, 0, &[], &[lk::P0]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    // Discard Grizzly Bears to Raven's Crime.
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bears],
        },
    )
    .unwrap();
    // Pitchstone Wall triggers: choose to sacrifice Pitchstone Wall.
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (0, 1));
    assert_eq!(options, vec![wall]);
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![wall],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, pitchstone_wall()).is_some());
    assert!(in_hand(&e, lk::P0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&e, lk::P0, index::GRIZZLY_BEARS).is_none());

    // Declining to sacrifice keeps Pitchstone Wall and leaves the discarded card in graveyard.
    let mut e_no = lk::game(
        SEED,
        &[pitchstone_wall()],
        &[],
        &[index::RAVEN_S_CRIME, index::GRIZZLY_BEARS, plains()],
        &[],
    );
    let bears_no = in_hand(&e_no, lk::P0, index::GRIZZLY_BEARS).unwrap();
    lk::float(&mut e_no, lk::P0, &[(ManaColor::Black, 1)]);
    lk::announce(
        &mut e_no,
        lk::P0,
        index::RAVEN_S_CRIME,
        0,
        0,
        &[],
        &[lk::P0],
    );
    pass_until(&mut e_no, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e_no.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bears_no],
        },
    )
    .unwrap();
    pass_until(&mut e_no, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e_no.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e_no);

    assert!(on_battlefield(&e_no, lk::P0, pitchstone_wall()).is_some());
    assert!(in_graveyard(&e_no, lk::P0, index::GRIZZLY_BEARS).is_some());
}
