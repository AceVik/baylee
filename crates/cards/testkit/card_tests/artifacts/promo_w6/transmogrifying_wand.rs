//! Transmogrifying Wand behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn transmogrifying_wand() -> CardIndex {
    card_index("921345ce-2eaf-4b95-b65d-1c27204665ed")
}

#[test]
fn transmogrifying_wand_enters_with_3_charge_and_turns_creature_into_ox() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains()])
        .battlefield(1, &[hill_giant()])
        .hand(0, &[transmogrifying_wand()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let first_three: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(3).collect();
    tap_mana_where(&mut engine, p0, |id| first_three.contains(&id));
    cast_with_floating(&mut engine, p0, transmogrifying_wand());
    pass_until(&mut engine, stack_is_empty);

    let wand = on_battlefield(&engine, p0, transmogrifying_wand()).expect("Wand on board");
    let opp_giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");
    assert_eq!(counters_on(&engine, wand, CounterKind::Charge), 3);

    // {1}, {T}, Remove a charge counter (sorcery speed): destroy target creature; controller gets 2/4 white Ox.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, transmogrifying_wand(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_giant],
                players: Vec::new(),
            },
        )
        .expect("target opponent Hill Giant");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, wand, CounterKind::Charge), 2);
    assert!(in_graveyard(&engine, p1, hill_giant()).is_some());

    let oxen = tokens_of(&engine, p1);
    assert_eq!(oxen.len(), 1);
    let ox = oxen[0];
    assert_eq!(pt(&engine, ox), (2, 4));
    assert_eq!(
        engine.state().object(ox).unwrap().characteristics().colors,
        baylee_core::color::ColorSet::from_slice(&[baylee_core::color::Color::White])
    );
    assert!(
        engine
            .state()
            .object(ox)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::OX)
    );

    // Ability is sorcery speed only (cannot activate on opponent's turn).
    reach_their_main_phase(&mut engine, p1);
    engine
        .apply(p1, PlayerAction::PassPriority)
        .expect("P1 passes");
    assert!(!ability_offered(&engine, wand, 0));
}
