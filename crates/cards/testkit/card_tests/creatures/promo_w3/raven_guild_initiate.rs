//! `cards/creatures/promo_w3/raven_guild_initiate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn raven_guild_initiate() -> CardIndex {
    card_index("67a1529f-aa37-4df8-97e3-5b1d8c03a76f")
}

/// Raven Guild Initiate ({2}{U} 1/4 Human Wizard):
/// "Morph—Return a Bird you control to its owner's hand."
#[test]
fn raven_guild_initiate_turns_face_up_by_bouncing_a_bird_you_control() {
    // Without a Bird you control, cannot turn face up.
    let mut e_no_bird = lk::game(
        SEED,
        &[grizzly_bears()],
        &[index::EAGLE_OF_THE_WATCH],
        &[raven_guild_initiate()],
        &[],
    );
    lk::float(&mut e_no_bird, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e_no_bird, lk::P0, raven_guild_initiate());
    if matches!(e_no_bird.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e_no_bird, CastModeKind::Disguise);
        e_no_bird
            .apply(lk::P0, PlayerAction::ChooseMode(slot))
            .unwrap();
    }
    lk::settle(&mut e_no_bird);
    assert!(
        !lk::offered(
            &e_no_bird,
            raven_guild_initiate(),
            lk::P0,
            baylee_engine::choice::TURN_FACE_UP
        ),
        "opponent's Bird and own non-Bird do not satisfy Morph cost"
    );

    // With Eagle of the Watch under P0's control, returning it turns Initiate face up as 1/4.
    let mut e = lk::game(
        SEED,
        &[index::EAGLE_OF_THE_WATCH],
        &[],
        &[raven_guild_initiate()],
        &[],
    );
    let eagle = lk::obj(&e, lk::P0, index::EAGLE_OF_THE_WATCH);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 3)]);
    cast_with_floating(&mut e, lk::P0, raven_guild_initiate());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&e, CastModeKind::Disguise);
        e.apply(lk::P0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    lk::settle(&mut e);

    let init = lk::obj(&e, lk::P0, raven_guild_initiate());
    assert!(
        e.state()
            .object(init)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, init), (2, 2));

    e.apply(
        lk::P0,
        PlayerAction::ActivateAbility {
            source: init,
            ability_index: baylee_engine::choice::TURN_FACE_UP,
        },
    )
    .unwrap();
    let Pending::ChooseCards {
        player, options, ..
    } = e.pending().clone()
    else {
        panic!("expected Bird bounce prompt, got {:?}", e.pending());
    };
    assert!(options.contains(&eagle));
    e.apply(
        player,
        PlayerAction::ChooseObjects {
            objects: vec![eagle],
        },
    )
    .unwrap();

    assert_eq!(lk::zone_of(&e, eagle), Zone::Hand);
    assert!(
        !e.state()
            .object(init)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert_eq!(pt(&e, init), (1, 4));
}
