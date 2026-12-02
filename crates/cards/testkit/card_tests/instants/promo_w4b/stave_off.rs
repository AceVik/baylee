//! `Stave Off` — `{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn stave_off() -> CardIndex {
    card_index("c77c23bc-efde-43ce-bf6f-7a8531d81d89")
}

/// Oracle: "Target creature gains protection from the color of your choice until end of turn."
#[test]
fn stave_off_grants_protection_from_chosen_color_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[stave_off()])
        .hand(1, &[lightning_bolt(), lightning_bolt()])
        .battlefield(0, &[plains(), index::HILL_GIANT])
        .battlefield(1, &[mountain(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();

    cast_from_hand(&mut engine, p0, stave_off());
    aim_at(&mut engine, p0, giant);
    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::ChooseColor { player, .. } => {
            assert_eq!(*player, p0);
            Some(PlayerAction::ChooseColor(ManaColor::Red))
        }
        _ => None,
    });

    // Red spell cannot target Giant this turn.
    partials_w1b_kit::let_the_engine_step(&mut engine);
    let mtn = on_battlefield(&engine, p1, mountain()).unwrap();
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(!options.contains(&giant));
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::ChooseTargets {
                    objects: vec![giant],
                    players: vec![],
                },
            )
            .is_err()
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Next turn protection wears off and Lightning Bolt can kill Giant.
    reach_their_main_phase(&mut engine, p1);
    let mtn = on_battlefield(&engine, p1, mountain()).unwrap();
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    aim_at(&mut engine, p1, giant);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, index::HILL_GIANT).is_some());
}
