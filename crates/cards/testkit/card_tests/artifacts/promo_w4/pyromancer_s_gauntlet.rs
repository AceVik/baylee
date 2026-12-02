//! `cards/artifacts/.../pyromancer_s_gauntlet.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pyromancer_s_gauntlet() -> CardIndex {
    card_index("5cbb70e7-a52c-4b35-bc31-d9a0a7df893c")
}

fn volcanic_spray() -> CardIndex {
    card_index("dcf3cd72-3c3d-4847-83be-105966b0cd6a")
}

fn chandra_the_firebrand() -> CardIndex {
    card_index("536c1112-694f-42f8-a7b1-604389e54a95")
}

/// Red instants, red sorceries, and red planeswalkers you control deal `+2`
/// damage; creatures and opponent spells do not.
#[test]
fn pyromancer_s_gauntlet_adds_two_damage_to_your_red_spells_and_planeswalker() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                pyromancer_s_gauntlet(),
                chandra_the_firebrand(),
                gray_ogre(),
                air_elemental(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[hill_giant()])
        .hand(0, &[lightning_bolt(), volcanic_spray()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let chandra = on_battlefield(&engine, p0, chandra_the_firebrand()).expect("Chandra on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let p1_giant = on_battlefield(&engine, p1, hill_giant()).expect("p1 Hill Giant on board");

    // 1. Chandra +1 (red planeswalker): 1 -> 3 damage kills p1's 3/3 Hill Giant.
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: chandra,
                ability_index: 0,
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(p1_giant).unwrap().zone,
        Zone::Graveyard
    );

    // 2. Lightning Bolt (red instant): 3 -> 5 damage to p1.
    let one_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    cast_with_floating(&mut engine, p0, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 15);

    // 3. Volcanic Spray (red sorcery): 1 -> 3 to each non-flying creature (kills 2/2 Ogre)
    //    and 1 -> 3 to each player (17 life p0, 12 life p1).
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, volcanic_spray());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(ogre).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().players[0].life, 17);
    assert_eq!(engine.state().players[1].life, 12);

    // 4. Red creature combat damage (not instant/sorcery/planeswalker) is NOT boosted.
    let p1_life_before = engine.state().players[1].life;
    let elemental = on_battlefield(&engine, p0, air_elemental()).expect("Air Elemental on board");
    let _ = attack_and_collect_blocks(&mut engine, elemental, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(engine.state().players[1].life, p1_life_before - 4);
}

/// Opponent's red instant gets no +2 damage bonus from your Pyromancer's Gauntlet.
#[test]
fn pyromancer_s_gauntlet_does_not_boost_opponents_red_instants() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[pyromancer_s_gauntlet()])
        .battlefield(1, &[mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].life, 17);
}
