//! `crates/cards/sets/2017/src/aer/tezzeret_the_schemer.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("49d64ecb-3a4f-4013-9a34-8b1539a91e96")
}

#[test]
fn tezzeret_the_schemer_etherium_cell_and_pump() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[sol_ring()])
        .battlefield(1, &[serra_angel()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Blue, 3);
    float_mana(&mut engine, p0, ManaColor::Black, 1);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    // +1 creates Etherium Cell artifact token.
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    let cells = tokens_of(&engine, p0);
    assert_eq!(cells.len(), 1);
    let cell = cells[0];
    assert!(types(&engine, cell).contains(TypeSet::ARTIFACT));

    // With 2 artifacts (Sol Ring + Etherium Cell), -2 gives +2/-2 until end of turn.
    cross_into_the_next_own_main(&mut engine, p0);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, angel), (6, 2));

    // Cracking Etherium Cell adds 1 mana of the chosen color and sacrifices the token.
    let mana_action = match engine.pending() {
        Pending::Priority { legal, .. } => legal
            .abilities
            .iter()
            .find(|&&(src, _)| src == cell)
            .map(|&(source, ability_index)| PlayerAction::ActivateAbility {
                source,
                ability_index,
            })
            .expect("cell mana ability offered"),
        other => panic!("expected priority, got {other:?}"),
    };
    engine.apply(p0, mana_action).unwrap();
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Black))
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Black),
        1
    );
    assert_eq!(tokens_of(&engine, p0).len(), 0);
}

#[test]
fn tezzeret_the_schemer_emblem_animates_artifact_at_combat() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[card(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tezzeret = on_battlefield(&engine, p0, card()).expect("Tezzeret");
    let ring = on_battlefield(&engine, p0, sol_ring()).expect("ring");
    add_loyalty(&mut engine, p0, tezzeret, 2);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    target_objects(&mut engine, p0, &[ring]);
    pass_until(&mut engine, stack_is_empty);
    assert!(types(&engine, ring).contains(TypeSet::ARTIFACT));
    assert!(types(&engine, ring).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, ring), (5, 5));
}
