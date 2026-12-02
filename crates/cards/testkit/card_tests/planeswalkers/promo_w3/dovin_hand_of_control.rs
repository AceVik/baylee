//! `crates/cards/sets/2019/src/pwar/dovin_hand_of_control.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("95bbe04c-bcea-461d-9946-6c1a35dfbeb1")
}

#[test]
fn dovin_hand_of_control_taxes_opponent_spells_and_prevents_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[card()])
        .battlefield(1, &[gray_ogre()])
        .hand(0, &[lightning_bolt()])
        .hand(1, &[sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("opp ogre");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[ogre]);
    pass_until(&mut engine, stack_is_empty);

    // Damage to the targeted permanent is prevented until your next turn.
    float_mana(&mut engine, p0, ManaColor::Red, 1);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    target_objects(&mut engine, p0, &[ogre]);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_some());

    // On opponent's main phase, Sol Ring ({1}) costs {2} because of Dovin's static tax.
    reach_their_main_phase(&mut engine, p1);
    let ring = in_hand(&engine, p1, sol_ring()).expect("opp ring");
    float_mana(&mut engine, p1, ManaColor::Colorless, 1);
    let can_cast_with_one = matches!(
        engine.pending(),
        Pending::Priority { legal, .. } if legal.castable.contains(&ring)
    );
    assert!(!can_cast_with_one);

    float_mana(&mut engine, p1, ManaColor::Colorless, 1);
    let can_cast_with_two = matches!(
        engine.pending(),
        Pending::Priority { legal, .. } if legal.castable.contains(&ring)
    );
    assert!(can_cast_with_two);

    // Combat damage dealt by the ogre is also prevented until p0's next turn.
    attack_and_collect_blocks(&mut engine, ogre, p0);
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.step == Step::CombatEnd);
    assert_eq!(engine.state().players[0].life, 20);
}
