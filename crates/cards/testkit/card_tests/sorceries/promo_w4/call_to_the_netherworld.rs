//! `cards/sorceries/promo_w4/call_to_the_netherworld.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "a28ef7a5-4b47-4429-838b-a64a7c0701d0"
fn call_to_the_netherworld() -> CardIndex {
    card_index("a28ef7a5-4b47-4429-838b-a64a7c0701d0")
}

/// `Call to the Netherworld` (`{B}`): returns only a target black creature card
/// from your graveyard to your hand, excluding nonblack creatures and noncreatures.
#[test]
fn call_to_the_netherworld_returns_target_black_creature_from_graveyard() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp()])
        .hand(
            0,
            &[
                call_to_the_netherworld(),
                index::BLACK_KNIGHT,
                index::GRIZZLY_BEARS,
                swamp(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let knight = hand_to_graveyard(&mut engine, p0, index::BLACK_KNIGHT);
    let bears = hand_to_graveyard(&mut engine, p0, index::GRIZZLY_BEARS);
    let dead_swamp = hand_to_graveyard(&mut engine, p0, swamp());

    cast_from_hand(&mut engine, p0, call_to_the_netherworld());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!(
            "expected graveyard creature target, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(
        options,
        vec![knight],
        "only the black creature card in your graveyard is a legal target"
    );
    assert!(!options.contains(&bears) && !options.contains(&dead_swamp));

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![knight],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(knight).unwrap().zone, Zone::Hand);
}

/// Madness `{0}`: discarding `Call to the Netherworld` during an opponent's
/// turn exiles it and lets you cast it for `{0}` ignoring sorcery timing.
#[test]
fn call_to_the_netherworld_madness_casts_for_zero_on_opponents_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[island(), island(), island(), island(), island(), island()],
        )
        .hand(
            0,
            &[
                call_to_the_netherworld(),
                index::PRYING_EYES,
                index::BLACK_KNIGHT,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let knight = hand_to_graveyard(&mut engine, p0, index::BLACK_KNIGHT);
    let call_id = in_hand(&engine, p0, call_to_the_netherworld()).unwrap();

    // Advance to P1's main phase and cast Prying Eyes ({4}{U}{U}) with 0 mana left over.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, index::PRYING_EYES);

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                player,
                min: 2,
                max: 2,
                ..
            } if *player == p0
        )
    });
    let other = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(p0))
        .iter()
        .copied()
        .find(|&id| id != call_id)
        .expect("Prying Eyes drew another card to discard");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![call_id, other],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::Madness { card },
                ..
            } if *player == p0 && *card == call_id
        )
    });
    assert_eq!(engine.state().object(call_id).unwrap().zone, Zone::Exile);
    assert_eq!(engine.state().players[0].mana_pool.total(), 0);

    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    aim_at(&mut engine, p0, knight);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().turn.active,
        p1,
        "madness cast a sorcery during opponent's turn for {{0}}"
    );
    assert_eq!(engine.state().object(knight).unwrap().zone, Zone::Hand);
    assert_eq!(
        engine.state().object(call_id).unwrap().zone,
        Zone::Graveyard
    );
}
