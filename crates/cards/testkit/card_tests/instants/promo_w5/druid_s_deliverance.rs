//! `sets/2012/src/rtr/druid_s_deliverance.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn druid_s_deliverance() -> CardIndex {
    card_index("fde7645a-5f02-4d5f-b38c-8390f325899e")
}

/// Druid's Deliverance (`fde7645a-5f02-4d5f-b38c-8390f325899e`) — {1}{G} Instant:
/// "Prevent all combat damage that would be dealt to you this turn. Populate."
#[test]
fn druid_s_deliverance_prevents_combat_damage_to_you_and_populates_token() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[index::RAISE_THE_ALARM, druid_s_deliverance()],
        &[],
    );
    let giant = lk::obj(&e, P1, index::HILL_GIANT);

    // Create two 1/1 Soldier tokens on P0's turn so Populate has tokens to copy.
    lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
    lk::cast_at(&mut e, P0, index::RAISE_THE_ALARM, &[], &[]);

    reach_their_main_phase(&mut e, P1);
    lk::attack(&mut e, &[giant]);
    lk::block(&mut e, &[]);
    lk::pass_once(&mut e);

    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, druid_s_deliverance());
    lk::pass_once(&mut e);
    lk::pass_once(&mut e);

    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected populate token choice, got {:?}", e.pending());
    };
    assert_eq!((player, options.len()), (P0, 2));
    e.apply(
        P0,
        PlayerAction::ChooseObjects {
            objects: vec![options[0]],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, P0), 20, "combat damage to P0 prevented");
    let tokens = e
        .state()
        .battlefield_seen()
        .filter(|&id| {
            e.state()
                .object(id)
                .is_some_and(|o| o.controller == P0 && o.token.is_some())
        })
        .count();
    assert_eq!(tokens, 3, "populate created a third Soldier token");
}
