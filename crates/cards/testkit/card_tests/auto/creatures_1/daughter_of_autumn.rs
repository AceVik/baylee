use super::*;
use baylee_core::generated::index;

#[test]
fn daughter_of_autumn_redirects_one_damage_dealt_to_an_opponents_white_creature() {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let card = card_index("45f3b9f2-3fce-4f91-bcbd-de069e5f9e4c");
    let bolt = lightning_bolt();
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[bolt, bolt])
        .battlefield(0, &[card, plains(), mountain(), mountain()])
        .battlefield(1, &[index::SERRA_ANGEL, grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, caster);
    let daughter = on_battlefield(&engine, caster, card).unwrap();
    let angel = on_battlefield(&engine, opponent, index::SERRA_ANGEL).unwrap();
    let bears = on_battlefield(&engine, opponent, grizzly_bears()).unwrap();

    tap_all_mana(&mut engine, caster);
    engine
        .apply(
            caster,
            PlayerAction::ActivateAbility {
                source: daughter,
                ability_index: 0,
            },
        )
        .unwrap();
    assert!(
        engine
            .apply(
                caster,
                PlayerAction::ChooseTargets {
                    objects: vec![bears],
                    players: vec![],
                },
            )
            .is_err()
    );
    aim_at(&mut engine, caster, angel);
    pass_until(&mut engine, |e| at_rest(e, caster));

    cast_with_floating(&mut engine, caster, bolt);
    aim_at(&mut engine, caster, angel);
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert_eq!(engine.state().object(angel).unwrap().damage, 2);
    assert_eq!(engine.state().object(daughter).unwrap().damage, 1);

    cast_with_floating(&mut engine, caster, bolt);
    aim_at(&mut engine, caster, angel);
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert_eq!(engine.state().object(angel).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().object(daughter).unwrap().damage, 1);
}

#[test]
fn daughter_of_autumn_leaving_does_not_prevent_damage_to_the_target() {
    for leave_before_resolution in [false, true] {
        check_damage_after_daughter_leaves(leave_before_resolution);
    }
}

fn check_damage_after_daughter_leaves(leave_before_resolution: bool) {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let card = card_index("45f3b9f2-3fce-4f91-bcbd-de069e5f9e4c");
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[index::SWORDS_TO_PLOWSHARES, lightning_bolt()])
        .battlefield(0, &[card, plains(), plains(), mountain()])
        .battlefield(1, &[index::SERRA_ANGEL])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, caster);
    let daughter = on_battlefield(&engine, caster, card).unwrap();
    let angel = on_battlefield(&engine, opponent, index::SERRA_ANGEL).unwrap();

    tap_all_mana(&mut engine, caster);
    engine
        .apply(
            caster,
            PlayerAction::ActivateAbility {
                source: daughter,
                ability_index: 0,
            },
        )
        .unwrap();
    aim_at(&mut engine, caster, angel);
    if leave_before_resolution {
        pass_until(&mut engine, |e| {
            !stack_is_empty(e)
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == caster)
        });
    } else {
        pass_until(&mut engine, |e| at_rest(e, caster));
    }

    cast_with_floating(&mut engine, caster, index::SWORDS_TO_PLOWSHARES);
    aim_at(&mut engine, caster, daughter);
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert_eq!(engine.state().object(daughter).unwrap().zone, Zone::Exile);

    // CR 614.9: redirection to an object that has left the battlefield does not apply.
    cast_with_floating(&mut engine, caster, lightning_bolt());
    aim_at(&mut engine, caster, angel);
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert_eq!(engine.state().object(angel).unwrap().damage, 3);
}
