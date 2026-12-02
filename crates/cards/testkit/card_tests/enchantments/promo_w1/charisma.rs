//! `cards/1999/src/uds/charisma.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn charisma() -> CardIndex {
    card_index("d2abfcd1-c00c-43fa-a9ca-a9577b3c8a60")
}

/// `Charisma` ({U}{U}{U}, Enchantment — Aura):
/// Enchant creature; whenever enchanted creature deals damage to a creature,
/// gain control of the damaged creature for as long as `Charisma` remains on
/// the battlefield.
#[test]
fn charisma_steals_damaged_creature_while_charisma_remains_in_play() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                forest(),
                forest(),
                orcish_artillery(),
            ],
        )
        .battlefield(1, &[earth_elemental()])
        .hand(0, &[charisma(), naturalize()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let artillery = on_battlefield(&engine, p0, orcish_artillery()).unwrap();
    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();

    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| islands.contains(&id));
    cast_with_floating(&mut engine, p0, charisma());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![artillery],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let charisma_id = on_battlefield(&engine, p0, charisma()).unwrap();
    assert_eq!(aura_kit::attached_to(&engine, charisma_id), Some(artillery));

    // Orcish Artillery deals 2 noncombat damage to 4/5 Earth Elemental -> Charisma steals it!
    activate(&mut engine, p0, orcish_artillery(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elemental],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 17);
    assert_eq!(aura_kit::controller_of(&engine, elemental), p0);

    // Destroy Charisma -> control of Earth Elemental returns to P1.
    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| forests.contains(&id));
    cast_with_floating(&mut engine, p0, naturalize());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![charisma_id],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, charisma()).is_some());
    assert_eq!(aura_kit::controller_of(&engine, elemental), p1);
}
