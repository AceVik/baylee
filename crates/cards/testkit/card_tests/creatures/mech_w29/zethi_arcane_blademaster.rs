#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_cards_dsl::counters;
use baylee_core::generated::index::ZETHI_ARCANE_BLADEMASTER;

#[test]
fn zethi_kicked_exiles_instant_with_kick_counter_and_copies_on_attack() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[plains(), island(), island(), island(), mountain()])
        .hand(0, &[ZETHI_ARCANE_BLADEMASTER, lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bolt = in_hand(&engine, p0, lightning_bolt()).unwrap();
    engine
        .dev_state_mut(p0)
        .unwrap()
        .move_object(
            bolt,
            ZoneLocation::Graveyard(p0),
            ZonePosition::Top,
            Cause::Effect,
        )
        .unwrap();
    let mtn = on_battlefield(&engine, p0, mountain()).unwrap();
    tap_mana_except(&mut engine, p0, mtn); // plains + 3 islands = {1}{W}{U} + 1 kick
    cast_from_hand(&mut engine, p0, ZETHI_ARCANE_BLADEMASTER);
    engine.apply(p0, PlayerAction::ChooseNumber(1)).unwrap(); // kicked once
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!(
            "expected Zethi ETB ChooseTargets, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((min, max), (0, 1));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bolt],
                players: vec![],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    assert_eq!(engine.state().object(bolt).unwrap().zone, Zone::Exile);
    assert_eq!(
        engine
            .state()
            .object(bolt)
            .unwrap()
            .counters
            .get(counters::KICK),
        1
    );

    // Advance cleanly to p0's next turn (turn 3) so Zethi has no summoning sickness and lands untap.
    let zethi = on_battlefield(&engine, p0, ZETHI_ARCANE_BLADEMASTER).unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3
            && e.state().turn.active == p0
            && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(zethi, Defender::Player(p1))],
            },
        )
        .unwrap();
    // Float {R} with Mountain before resolving the attack trigger.
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    match engine.pending().clone() {
        Pending::ChooseCards { options, .. } => {
            assert_eq!(options, vec![bolt]);
            engine
                .apply(
                    p0,
                    PlayerAction::ChooseObjects {
                        objects: vec![bolt],
                    },
                )
                .unwrap();
        }
        Pending::YesNo { .. } => {
            engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
        }
        other => panic!("expected copy-cast offer, got {other:?}"),
    }
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                p0,
                PlayerAction::ChooseTargets {
                    objects: vec![],
                    players: vec![p1],
                },
            )
            .unwrap();
    }
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    assert_eq!(engine.state().players[1].life, 17);
}
