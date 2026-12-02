//! `cards/artifacts/.../helvault.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn helvault() -> CardIndex {
    card_index("fa3d8a6f-dc5b-4890-a806-f785a41660c7")
}

/// Helvault exiles a creature you control for `{1}, {T}` and a creature you
/// don't control for `{7}, {T}`, then returns both to owners' control when
/// Helvault dies.
#[test]
fn helvault_exiles_both_sides_and_returns_them_under_owners_control_on_death() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                helvault(),
                gray_ogre(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[hill_giant()])
        .hand(0, &[disenchant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vault = on_battlefield(&engine, p0, helvault()).expect("Helvault on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");
    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    // Ability 0 ({1}, {T}): exile target creature you control.
    let one_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| one_land.contains(&id));
    activate(&mut engine, p0, helvault(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(ogre).unwrap().zone, Zone::Exile);

    // Next p0 main phase: Ability 1 ({7}, {T}) exiles p1's Hill Giant.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, helvault(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(giant).unwrap().zone, Zone::Exile);

    // Next p0 main phase: Disenchant destroys Helvault -> linked exiled cards return to owners.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    let dis_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| dis_lands.contains(&id));
    cast_with_floating(&mut engine, p0, disenchant());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![vault],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(vault).unwrap().zone, Zone::Graveyard);
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_some());
    assert!(on_battlefield(&engine, p1, hill_giant()).is_some());
}
