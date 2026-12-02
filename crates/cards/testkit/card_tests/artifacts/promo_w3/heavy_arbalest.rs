#[allow(clippy::wildcard_imports)]
use super::*;

fn heavy_arbalest() -> CardIndex {
    card_index("748fd75b-c61b-4e02-889d-b7dab23319ef")
}

#[test]
fn heavy_arbalest_grants_two_damage_ping_and_keeps_wearer_tapped() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                heavy_arbalest(),
                gray_ogre(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let p1_ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let ping_idx = baylee_engine::choice::granted_ability(0);

    assert!(
        !priority_offer(&engine)
            .abilities
            .contains(&(p0_ogre, ping_idx))
    );
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, heavy_arbalest(), 0);
    let _ = aim_at(&mut engine, p0, p0_ogre);
    pass_until(&mut engine, stack_is_empty);

    assert!(
        priority_offer(&engine)
            .abilities
            .contains(&(p0_ogre, ping_idx))
    );
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: p0_ogre,
                ability_index: ping_idx,
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
    assert!(is_tapped(&engine, p0_ogre));

    // Through P0's next untap step, equipped creature remains tapped.
    assert!(walk_to_own_main(&mut engine, p0));
    assert!(is_tapped(&engine, p0_ogre));
}
