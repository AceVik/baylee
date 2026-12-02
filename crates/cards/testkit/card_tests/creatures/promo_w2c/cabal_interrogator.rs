//! `cards/creatures/scg/cabal_interrogator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cabal_interrogator() -> CardIndex {
    card_index("769ae101-73cc-4ac5-8f46-8af8e7de6581")
}

/// Cabal Interrogator ({1}{B} 1/1 Zombie Wizard):
/// "{X}{B}, {T}: Target player reveals X cards from their hand and you choose
/// one of them. That player discards that card. Activate only as a sorcery."
#[test]
fn cabal_interrogator_reveals_x_cards_and_forces_discard_at_sorcery_speed() {
    let mut e = lk::game(
        SEED,
        &[cabal_interrogator()],
        &[],
        &[],
        &[plains(), grizzly_bears(), mountain()],
    );
    let interrogator = lk::obj(&e, lk::P0, cabal_interrogator());
    let p1_bears = in_hand(&e, lk::P1, grizzly_bears()).unwrap();
    let p1_mtn = in_hand(&e, lk::P1, mountain()).unwrap();

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 1), (ManaColor::Colorless, 2)],
    );
    activate(&mut e, lk::P0, cabal_interrogator(), 0);
    e.apply(lk::P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::aim(&mut e, &[], &[lk::P1]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player, min, max, ..
    } = e.pending().clone()
    else {
        panic!("expected P1 reveal choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P1);
    assert_eq!((min, max), (2, 2));

    e.apply(
        lk::P1,
        PlayerAction::ChooseObjects {
            objects: vec![p1_bears, p1_mtn],
        },
    )
    .unwrap();

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = e.pending().clone()
    else {
        panic!("expected P0 discard choice, got {:?}", e.pending());
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 2);

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![p1_bears],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(lk::tapped(&e, interrogator));
    assert_eq!(lk::zone_of(&e, p1_bears), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, p1_mtn), Zone::Hand);

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P0),
    );
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
    assert!(!lk::offered(&e, cabal_interrogator(), lk::P0, 0));
}
