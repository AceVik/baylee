//! Sorcerer's Wand behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sorcerer_s_wand() -> CardIndex {
    card_index("0edc8ad3-2920-4b25-8a86-98ce216111d1")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

fn prodigal_sorcerer() -> CardIndex {
    card_index("5e961d15-5972-4e4b-9385-1cd7cd7c6bbe")
}

fn granted_ping_index(engine: &Engine<RegistryLookup>, creature: ObjectId) -> u32 {
    priority_offer(engine)
        .abilities
        .into_iter()
        .find_map(|(id, ai)| {
            (id == creature && baylee_engine::choice::granted_slot(ai).is_some()).then_some(ai)
        })
        .expect("granted Sorcerer's Wand ping ability offered")
}

#[test]
fn sorcerers_wand_deals_1_for_nonwizard_and_2_to_planeswalker_for_wizard() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                sorcerer_s_wand(),
                benalish_hero(),
                prodigal_sorcerer(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .battlefield(1, &[island(), island(), island(), island()])
        .hand(1, &[jace_the_mind_sculptor()])
        .start();
    keep_mulligans(&mut engine);

    // Let P1 cast Jace so he enters with printed starting loyalty counters.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, jace_the_mind_sculptor());
    pass_until(&mut engine, stack_is_empty);

    assert!(walk_to_own_main(&mut engine, p0));

    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    let wizard = on_battlefield(&engine, p0, prodigal_sorcerer()).expect("Wizard on board");
    let jace = on_battlefield(&engine, p1, jace_the_mind_sculptor()).expect("Jace on board");
    assert_eq!(counters_on(&engine, jace, CounterKind::Loyalty), 3);

    // Equip non-Wizard Hero -> granted {T} deals 1 damage to P1.
    let first_three: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(3).collect();
    tap_mana_where(&mut engine, p0, |id| first_three.contains(&id));
    activate(&mut engine, p0, sorcerer_s_wand(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("equip Hero");
    pass_until(&mut engine, stack_is_empty);

    let hero_ping = granted_ping_index(&engine, hero);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: hero,
                ability_index: hero_ping,
            },
        )
        .expect("activate granted ping on Hero");
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: Vec::new(),
                players: vec![p1],
            },
        )
        .expect("target P1");
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 19);

    // Move Wand to Wizard (Prodigal Sorcerer) -> granted {T} deals 2 damage to Jace.
    let rest_three: Vec<ObjectId> = lands_of(&engine, p0)
        .into_iter()
        .filter(|id| !is_tapped(&engine, *id))
        .take(3)
        .collect();
    tap_mana_where(&mut engine, p0, |id| rest_three.contains(&id));
    activate(&mut engine, p0, sorcerer_s_wand(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![wizard],
                players: Vec::new(),
            },
        )
        .expect("equip Wizard");
    pass_until(&mut engine, stack_is_empty);

    let wizard_ping = granted_ping_index(&engine, wizard);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: wizard,
                ability_index: wizard_ping,
            },
        )
        .expect("activate granted ping on Wizard");
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![jace],
                players: Vec::new(),
            },
        )
        .expect("target Jace");
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, jace, CounterKind::Loyalty), 1);
}
