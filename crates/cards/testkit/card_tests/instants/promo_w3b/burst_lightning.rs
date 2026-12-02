//! `Burst Lightning` — `{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn burst_lightning() -> CardIndex {
    card_index("ac2086fe-98ee-4280-9c7c-c5c2d6548a8b")
}

fn answer_kicker(engine: &mut Engine<RegistryLookup>, seat: PlayerId, kick: bool) {
    match engine.pending().clone() {
        Pending::YesNo {
            prompt: YesNoPrompt::Kicker,
            ..
        } => {
            engine.apply(seat, PlayerAction::YesNo(kick)).unwrap();
        }
        Pending::ChooseCastMode { options, .. } => {
            let kind = if kick {
                CastModeKind::Kicked
            } else {
                CastModeKind::Normal
            };
            let idx = options.iter().position(|o| o.kind == kind).unwrap();
            engine.apply(seat, PlayerAction::ChooseMode(idx)).unwrap();
        }
        _ => assert!(!kick, "expected kicker prompt when kickable"),
    }
}

/// Oracle: "Kicker {4}. Burst Lightning deals 2 damage to any target.
/// If this spell was kicked, it deals 4 damage instead."
#[test]
fn burst_lightning_deals_two_unkicked_and_four_kicked_to_creature_or_player() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[burst_lightning()])
        .battlefield(0, &[mountain()])
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    cast_from_hand(&mut engine, p0, burst_lightning());
    answer_kicker(&mut engine, p0, false);
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Battlefield);
    assert_eq!(partials_w1b_kit::damage_on(&engine, giant), 2);

    // Kicked Burst Lightning at player deals 4 damage.
    let mut engine2 = Duel::new(SEED, mountain())
        .hand(0, &[burst_lightning()])
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), mountain(), mountain()],
        )
        .start();
    keep_mulligans(&mut engine2);
    reach_main_phase(&mut engine2, p0);

    cast_from_hand(&mut engine2, p0, burst_lightning());
    answer_kicker(&mut engine2, p0, true);
    engine2
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine2, stack_is_empty);
    assert_eq!(life_of(&engine2, p1), 16);
}
