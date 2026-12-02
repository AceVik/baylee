//! `cards/creatures/ons/gigapede.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn gigapede() -> CardIndex {
    card_index("9be31785-2975-424f-aada-25ee2a0bf6d8")
}

/// Gigapede ({3}{G}{G} 6/1 Insect):
/// "Shroud"
/// "At the beginning of your upkeep, if this card is in your graveyard, you may
/// discard a card. If you do, return this card to your hand."
#[test]
fn gigapede_has_shroud_and_cannot_be_targeted_by_either_player() {
    let mut e = lk::game(
        SEED,
        &[gigapede(), grizzly_bears()],
        &[],
        &[giant_growth()],
        &[lightning_bolt()],
    );
    let giga = lk::obj(&e, lk::P0, gigapede());
    let bears = lk::obj(&e, lk::P0, grizzly_bears());

    assert_eq!(pt(&e, giga), (6, 1));
    assert!(keywords(&e, giga).contains(KeywordSet::SHROUD));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, lk::P0, giant_growth());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice");
    };
    assert!(!options.contains(&giga));
    assert!(options.contains(&bears));
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    reach_their_main_phase(&mut e, lk::P1);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice");
    };
    assert!(!options.contains(&giga));
    assert!(options.contains(&bears));
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);
}

#[test]
fn gigapede_returns_from_graveyard_on_upkeep_when_card_discarded() {
    let mut e = lk::game(SEED, &[], &[], &[gigapede(), mountain()], &[]);
    hand_to_graveyard(&mut e, lk::P0, gigapede());

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    reach_their_main_phase(&mut e, lk::P0);
    assert!(in_graveyard(&e, lk::P0, gigapede()).is_some());

    reach_their_main_phase(&mut e, lk::P1);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        min,
        max,
        options,
        ..
    } = e.pending().clone()
    else {
        unreachable!("waited for discard cost prompt");
    };
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (0, 1));
    let mtn = in_hand(&e, lk::P0, mountain()).unwrap();
    assert!(options.contains(&mtn));

    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![mtn] })
        .unwrap();
    reach_their_main_phase(&mut e, lk::P0);

    assert_eq!(lk::zone_of(&e, mtn), Zone::Graveyard);
    assert!(in_hand(&e, lk::P0, gigapede()).is_some());
    assert!(in_graveyard(&e, lk::P0, gigapede()).is_none());
}
