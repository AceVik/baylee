//! `cards/creatures/promo_w1a/wu_spy.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn wu_spy() -> CardIndex {
    card_index("4b681770-eea3-459c-ad5b-138834213f8c")
}

/// Wu Spy ({1}{U} 1/1 Human Soldier Rogue):
/// "When this creature enters, look at the top two cards of target player's
/// library. Put one of them into their graveyard."
#[test]
fn wu_spy_looks_at_top_two_of_target_players_library_and_mills_chosen_one() {
    let mut e = lk::game(
        SEED,
        &[island(), island()],
        &[],
        &[wu_spy()],
        &[mountain(), swamp()],
    );
    let p1_mountain = in_hand(&e, lk::P1, mountain()).unwrap();
    let p1_swamp = in_hand(&e, lk::P1, swamp()).unwrap();
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        state
            .move_object(
                p1_mountain,
                ZoneLocation::Library(lk::P1),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        state
            .move_object(
                p1_swamp,
                ZoneLocation::Library(lk::P1),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    e.refresh_offer();

    cast_from_hand(&mut e, lk::P0, wu_spy());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        player,
        player_options,
        ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!(player, lk::P0);
    assert!(player_options.contains(&lk::P0) && player_options.contains(&lk::P1));
    lk::aim(&mut e, &[], &[lk::P1]);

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
    assert_eq!(player, lk::P0);
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 2);
    assert!(options.contains(&p1_swamp) && options.contains(&p1_mountain));
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![p1_swamp],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P1, swamp()).is_some());
    assert!(in_graveyard(&e, lk::P0, swamp()).is_none());
    assert_eq!(
        e.state()
            .zones
            .list(ZoneLocation::Library(lk::P1))
            .last()
            .copied(),
        Some(p1_mountain),
        "the other looked-at card stays on top of target player's library"
    );
}
