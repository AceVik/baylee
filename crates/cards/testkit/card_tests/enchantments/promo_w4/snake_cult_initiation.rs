//! Behavioral test for `cards/enchantments/auras/mv_4/snake_cult_initiation.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn snake_cult_initiation() -> CardIndex {
    card_index("b6a64b19-e312-4e98-91bd-3bedca84eed3")
}

fn poison_of(engine: &Engine<RegistryLookup>, seat: PlayerId) -> u16 {
    engine.state().players[usize::from(seat.get())]
        .counters()
        .into_iter()
        .find_map(|(kind, amount)| (kind == CounterKind::Poison).then_some(amount))
        .unwrap_or(0)
}

#[test]
fn snake_cult_initiation_grants_poisonous_three_on_combat_damage_to_player() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), earth_elemental()])
        .hand(0, &[snake_cult_initiation()])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elemental = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    cast_aura_on(&mut engine, p0, snake_cult_initiation(), elemental);

    // 1. Blocked attack deals combat damage only to blocker: no poison counters given.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elemental, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(opp_bears, elemental)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::PostCombatMain
    });
    assert_eq!(poison_of(&engine, p1), 0);
    assert_eq!(life_of(&engine, p1), 20);

    // 2. Unblocked attack deals combat damage to P1: P1 gets 3 poison counters.
    next_turn_main(&mut engine, p0);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elemental, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::PostCombatMain
    });
    assert_eq!(life_of(&engine, p1), 16);
    assert_eq!(
        poison_of(&engine, p1),
        3,
        "poisonous 3 triggered on combat damage to player"
    );
}
