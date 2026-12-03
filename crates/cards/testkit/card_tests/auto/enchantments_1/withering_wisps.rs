use super::*;
use baylee_core::generated::index;
use baylee_engine::turn::Step;

#[test]
fn withering_wisps_uses_the_current_count_of_your_snow_swamps_each_turn() {
    let caster = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let card = card_index("ce65c6ed-e5d4-48d8-b569-4e2774b2912c");
    let snow_swamp = index::SNOW_COVERED_SWAMP;
    let creature = index::HILL_GIANT;
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[snow_swamp])
        .battlefield(
            0,
            &[
                card,
                snow_swamp,
                snow_swamp,
                swamp(),
                swamp(),
                index::STRIP_MINE,
            ],
        )
        .battlefield(1, &[snow_swamp, creature])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, caster);
    let wisps = on_battlefield(&engine, caster, card).unwrap();
    let giant = on_battlefield(&engine, opponent, creature).unwrap();
    let strip_mine = on_battlefield(&engine, caster, index::STRIP_MINE).unwrap();
    let activate = PlayerAction::ActivateAbility {
        source: wisps,
        ability_index: 1,
    };

    tap_mana_except(&mut engine, caster, strip_mine);
    engine.apply(caster, activate.clone()).unwrap();
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert_eq!(engine.state().object(giant).unwrap().damage, 1);
    assert!(ability_offered(&engine, wisps, 1));

    let snow_swamp_on_board = on_battlefield(&engine, caster, snow_swamp).unwrap();
    engine
        .apply(
            caster,
            PlayerAction::ActivateAbility {
                source: strip_mine,
                ability_index: 1,
            },
        )
        .unwrap();
    aim_at(&mut engine, caster, snow_swamp_on_board);
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert!(!ability_offered(&engine, wisps, 1));

    let land = in_hand(&engine, caster, snow_swamp).unwrap();
    engine
        .apply(caster, PlayerAction::PlayLand { card: land })
        .unwrap();
    assert!(ability_offered(&engine, wisps, 1));
    engine.apply(caster, activate.clone()).unwrap();
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert_eq!(engine.state().object(giant).unwrap().damage, 2);
    assert_eq!(engine.state().players[0].life, 18);
    assert_eq!(engine.state().players[1].life, 18);
    assert!(!ability_offered(&engine, wisps, 1));

    reach_their_main_phase(&mut engine, opponent);
    reach_their_main_phase(&mut engine, caster);
    tap_all_mana(&mut engine, caster);
    engine.apply(caster, activate).unwrap();
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert_eq!(engine.state().players[1].life, 17);
}

#[test]
fn withering_wisps_checks_for_creatures_again_at_resolution() {
    let caster = PlayerId::new(0);
    let card = card_index("ce65c6ed-e5d4-48d8-b569-4e2774b2912c");
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[index::RAISE_THE_ALARM])
        .battlefield(0, &[card, plains(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, caster);
    let wisps = on_battlefield(&engine, caster, card).unwrap();

    pass_until(&mut engine, |e| {
        e.state().turn.step == Step::End
            && !stack_is_empty(e)
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == caster)
    });
    cast_from_hand(&mut engine, caster, index::RAISE_THE_ALARM);
    pass_until(&mut engine, |e| at_rest(e, caster));
    assert_eq!(
        engine.state().object(wisps).unwrap().zone,
        Zone::Battlefield
    );
}
