//! `crates/cards/sets/2001/src/ody/balshan_beguiler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn balshan_beguiler() -> CardIndex {
    card_index("928a7fbc-ba34-42a9-947e-0f3bf1cba152")
}

/// Balshan Beguiler ({2}{U} 1/1 Human Wizard):
/// "Whenever this creature deals combat damage to a player, that player
/// reveals the top two cards of their library. You choose one of those cards
/// and put it into their graveyard."
#[test]
fn balshan_beguiler_controller_mills_one_of_damaged_players_top_two() {
    let mut e = lk::game(
        SEED,
        &[balshan_beguiler()],
        &[],
        &[],
        &[index::LIGHTNING_BOLT, index::GRIZZLY_BEARS],
    );
    let beguiler = lk::obj(&e, lk::P0, balshan_beguiler());
    let bolt = in_hand(&e, lk::P1, index::LIGHTNING_BOLT).unwrap();
    let bears = in_hand(&e, lk::P1, index::GRIZZLY_BEARS).unwrap();

    // Put Grizzly Bears then Lightning Bolt on top of P1's library.
    {
        let state = e.dev_state_mut(lk::P0).unwrap();
        state
            .move_object(
                bears,
                ZoneLocation::Library(lk::P1),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
        state
            .move_object(
                bolt,
                ZoneLocation::Library(lk::P1),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    e.refresh_offer();

    let _ = lk::attack(&mut e, &[beguiler]);
    lk::block(&mut e, &[]);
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
    assert_eq!(player, lk::P0, "Balshan Beguiler's controller chooses");
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 2);
    assert!(options.contains(&bolt));
    assert!(options.contains(&bears));

    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![bolt],
        },
    )
    .unwrap();
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 19);
    assert!(in_graveyard(&e, lk::P1, index::LIGHTNING_BOLT).is_some());
    assert!(in_graveyard(&e, lk::P0, index::LIGHTNING_BOLT).is_none());
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(lk::P1)).last(),
        Some(&bears),
        "unchosen card remains on top of damaged player's library"
    );
}
