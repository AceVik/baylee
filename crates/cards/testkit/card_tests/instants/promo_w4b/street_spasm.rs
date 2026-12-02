//! `Street Spasm` — `{X}{R}` instant with overload `{X}{X}{R}{R}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn street_spasm() -> CardIndex {
    card_index("95385d84-550c-4d6c-a889-62bdbc1d518d")
}

/// Oracle: "Street Spasm deals X damage to target creature without flying you don't control. Overload {X}{X}{R}{R}"
#[test]
fn street_spasm_normal_mode_hits_one_nonflying_opponent_creature() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[street_spasm()])
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), index::LLANOWAR_ELVES],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS, index::AZURE_DRAKE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_elves = on_battlefield(&engine, p0, index::LLANOWAR_ELVES).unwrap();
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let opp_drake = on_battlefield(&engine, p1, index::AZURE_DRAKE).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, street_spasm());

    let normal = choose_cast_kind(&engine, CastModeKind::Mode(0));
    engine.apply(p0, PlayerAction::ChooseMode(normal)).unwrap();

    let Pending::ChooseNumber { max, .. } = engine.pending().clone() else {
        panic!("expected X choice, got {:?}", engine.pending());
    };
    assert_eq!(max, 2);
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert_eq!(options, vec![opp_bears]);
    assert!(!options.contains(&own_elves));
    assert!(!options.contains(&opp_drake));

    aim_at(&mut engine, p0, opp_bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, p0, index::LLANOWAR_ELVES).is_some());
    assert!(on_battlefield(&engine, p1, index::AZURE_DRAKE).is_some());
}

#[test]
fn street_spasm_overload_hits_all_nonflying_opponent_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[street_spasm()])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::LLANOWAR_ELVES,
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(
            1,
            &[index::GRIZZLY_BEARS, index::HILL_GIANT, index::AZURE_DRAKE],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_elves = on_battlefield(&engine, p0, index::LLANOWAR_ELVES).unwrap();
    let own_van = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let opp_giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let opp_drake = on_battlefield(&engine, p1, index::AZURE_DRAKE).unwrap();

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, street_spasm());

    let overload = choose_cast_kind(&engine, CastModeKind::Mode(1));
    engine
        .apply(p0, PlayerAction::ChooseMode(overload))
        .unwrap();

    let Pending::ChooseNumber { max, .. } = engine.pending().clone() else {
        panic!("expected overload X choice, got {:?}", engine.pending());
    };
    assert_eq!(max, 2);
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();

    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(partials_w1b_kit::damage_on(&engine, opp_giant), 2);
    assert_eq!(partials_w1b_kit::damage_on(&engine, opp_drake), 0);
    assert_eq!(partials_w1b_kit::damage_on(&engine, own_elves), 0);
    assert_eq!(partials_w1b_kit::damage_on(&engine, own_van), 0);
}
