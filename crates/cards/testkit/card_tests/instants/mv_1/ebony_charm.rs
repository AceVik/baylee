//! `cards/instants/mv_1/ebony_charm.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::GRIZZLY_BEARS;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

fn ebony_charm() -> CardIndex {
    card_index("2f3237fe-9e07-4aad-8bc8-7ef4b510dd36")
}

/// Ebony Charm (2f3237fe-9e07-4aad-8bc8-7ef4b510dd36) — {B} Instant:
/// "Choose one —
/// • Target opponent loses 1 life and you gain 1 life.
/// • Exile up to three target cards from a single graveyard.
/// • Target creature gains fear until end of turn."
#[test]
fn ebony_charm_drains_one_life_or_grants_fear() {
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), GRIZZLY_BEARS])
        .hand(0, &[ebony_charm(), ebony_charm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, P0);

    let bears = on_battlefield(&engine, P0, GRIZZLY_BEARS).unwrap();

    // Mode 0: Target opponent loses 1 life and you gain 1 life.
    tap_all_mana(&mut engine, P0);
    cast_with_floating(&mut engine, P0, ebony_charm());
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("expected a mode choice, got {:?}", engine.pending())
    };
    let slot0 = options
        .iter()
        .position(|o| matches!(o.kind, CastModeKind::Mode(0)))
        .unwrap();
    engine.apply(P0, PlayerAction::ChooseMode(slot0)).unwrap();
    engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[1].life, 19);
    assert_eq!(engine.state().players[0].life, 21);

    // Mode 2: Target creature gains fear until end of turn.
    cast_with_floating(&mut engine, P0, ebony_charm());
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("expected a mode choice, got {:?}", engine.pending())
    };
    let slot2 = options
        .iter()
        .position(|o| matches!(o.kind, CastModeKind::Mode(2)))
        .unwrap();
    engine.apply(P0, PlayerAction::ChooseMode(slot2)).unwrap();
    aim_at(&mut engine, P0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .object(bears)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::FEAR)
    );
}

#[test]
fn ebony_charm_exiles_three_cards_from_the_chosen_graveyard() {
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp()])
        .hand(0, &[ebony_charm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, P0);
    seed_graveyard(&mut engine, P0, 1);
    seed_graveyard(&mut engine, P1, 4);
    let mine = engine
        .state()
        .zones
        .list(ZoneLocation::Graveyard(P0))
        .clone();
    let theirs = engine
        .state()
        .zones
        .list(ZoneLocation::Graveyard(P1))
        .clone();
    assert_eq!((mine.len(), theirs.len()), (1, 4));

    tap_all_mana(&mut engine, P0);
    cast_with_floating(&mut engine, P0, ebony_charm());
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!("expected a mode choice, got {:?}", engine.pending())
    };
    let slot1 = options
        .iter()
        .position(|o| matches!(o.kind, CastModeKind::Mode(1)))
        .unwrap();
    engine.apply(P0, PlayerAction::ChooseMode(slot1)).unwrap();
    let Pending::ChoosePlayer { options, .. } = engine.pending() else {
        panic!("expected the graveyard choice, got {:?}", engine.pending());
    };
    assert_eq!(options, &[P0, P1]);
    engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    let Pending::ChooseTargets {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected the targets, got {:?}", engine.pending())
    };
    assert_eq!((min, max), (0, 3));
    assert_eq!(options.len(), theirs.len());
    assert!(theirs.iter().all(|c| options.contains(c)));

    assert!(
        engine
            .apply(
                P0,
                PlayerAction::ChooseObjects {
                    objects: vec![mine[0], theirs[0]],
                },
            )
            .is_err(),
        "both targets must be in the chosen graveyard"
    );
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: theirs[..3].to_vec(),
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    for &card in &theirs[..3] {
        assert_eq!(
            engine.state().object(card).map(|o| o.zone),
            Some(baylee_engine::zone::Zone::Exile)
        );
    }
    for &card in theirs[3..].iter().chain(&mine) {
        assert_eq!(
            engine.state().object(card).map(|o| o.zone),
            Some(baylee_engine::zone::Zone::Graveyard),
            "only the chosen cards are exiled"
        );
    }
}
