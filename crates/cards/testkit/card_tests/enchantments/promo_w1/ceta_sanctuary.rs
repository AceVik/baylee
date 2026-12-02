//! `cards/2001/src/apc/ceta_sanctuary.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ceta_sanctuary() -> CardIndex {
    card_index("45c4e67c-e452-41c5-8baa-050819a1321f")
}

fn resolve_ceta_upkeep(
    engine: &mut Engine<RegistryLookup>,
    p0: PlayerId,
    accept: bool,
) {
    pass_until(engine, |e| {
        e.state().turn.active == p0
            && matches!(
                e.pending(),
                Pending::YesNo {
                    player,
                    prompt: YesNoPrompt::MayDo,
                    ..
                } if *player == p0
            )
    });
    engine.apply(p0, PlayerAction::YesNo(accept)).unwrap();
    if accept {
        pass_until(engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0)
        });
        let Pending::ChooseCards { options, min, max, .. } = engine.pending().clone() else {
            unreachable!()
        };
        assert_eq!((min, max), (1, 1));
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                },
            )
            .unwrap();
    }
    pass_until(engine, stack_is_empty);
}

/// `Ceta Sanctuary` ({2}{U}, Enchantment):
/// Upkeep intervening-if: no red/green permanent -> no trigger; red OR green ->
/// may draw 1 and discard 1; red AND green -> may draw 2 and discard 1;
/// declining draws and discards nothing.
#[test]
fn ceta_sanctuary_scales_upkeep_loot_by_red_and_green_permanents() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[ceta_sanctuary(), forest(), forest(), mountain()])
        .battlefield(1, &[fires_of_yavimaya()])
        .hand(0, &[llanowar_elves(), fires_of_yavimaya()])
        .start();
    keep_mulligans(&mut engine);

    // Turn 1 upkeep: P0 has no red or green permanent (P1's Fires ignored) -> no trigger.
    reach_main_phase(&mut engine, p0);
    assert!(engine.state().zones.list(ZoneLocation::Graveyard(p0)).is_empty());

    // Cast mono-green Llanowar Elves.
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| id == forests[0]);
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);

    // Turn 2 upkeep: controls green only -> draw 1, discard 1 (net library -1, graveyard +1).
    let lib_t2 = library_size(&engine, p0);
    let hand_t2 = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    resolve_ceta_upkeep(&mut engine, p0, true);
    assert_eq!(library_size(&engine, p0), lib_t2 - 1);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), hand_t2);
    assert_eq!(engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(), 1);

    // Cast red-green Fires of Yavimaya (in Turn 2 main phase).
    reach_main_phase(&mut engine, p0);
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, fires_of_yavimaya());
    pass_until(&mut engine, stack_is_empty);

    // Turn 3 upkeep: controls red and green -> draw 2, discard 1 (library -2, hand +1, gy +1).
    let lib_t3 = library_size(&engine, p0);
    let hand_t3 = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    resolve_ceta_upkeep(&mut engine, p0, true);
    assert_eq!(library_size(&engine, p0), lib_t3 - 2);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), hand_t3 + 1);
    assert_eq!(engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(), 2);

    // Turn 4 upkeep: decline MayDo -> draw 0, discard 0 (still 2 in graveyard).
    reach_main_phase(&mut engine, p0);
    let lib_t4 = library_size(&engine, p0);
    resolve_ceta_upkeep(&mut engine, p0, false);
    assert_eq!(library_size(&engine, p0), lib_t4);
    assert_eq!(engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(), 2);
}
