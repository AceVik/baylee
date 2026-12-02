//! Behavioral test for `cards/enchantments/auras/mv_5/fool_s_demise.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fool_s_demise() -> CardIndex {
    card_index("d719b761-a35d-4cec-b3fe-f0fc64278677")
}

#[test]
fn fool_s_demise_steals_enchanted_creature_on_death_and_returns_itself_to_hand() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                swamp(),
                swamp(),
            ],
        )
        .hand(
            0,
            &[fool_s_demise(), baylee_core::generated::index::DOOM_BLADE],
        )
        .battlefield(1, &[serra_angel()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    let p0_islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| p0_islands.contains(&id));
    cast_with_floating(&mut engine, p0, fool_s_demise());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_angel],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    cast_from_hand(&mut engine, p0, baylee_core::generated::index::DOOM_BLADE);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_angel],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let stolen = on_battlefield(&engine, p0, serra_angel())
        .expect("enchanted creature returned under Fool's Demise controller's control");
    assert_eq!(engine.state().object(stolen).unwrap().owner, p1);
    assert!(
        in_hand(&engine, p0, fool_s_demise()).is_some(),
        "Fool's Demise returned from graveyard to owner's hand"
    );
}
