//! Alchemist's Talent, played at a table of three. It enters with two
//! tapped Treasures. From level 2 a Treasure makes two mana of one colour for
//! its sacrifice. From level 3 a spell paid with Treasure mana deals its mana
//! value to each opponent, and a spell paid from lands deals nothing.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

fn alchemist_s_talent() -> CardIndex {
    card_index("5a2dfff5-9dba-42f5-bcca-918c16f23807")
}

/// `seat`'s untapped Mountains, `n` of them.
fn mountains(engine: &Engine<RegistryLookup>, seat: PlayerId, n: usize) -> Vec<ObjectId> {
    let found: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            engine.state().object(*id).is_some_and(|o| {
                o.controller == seat && o.card.is_some_and(|c| c.index == mountain())
            }) && !is_tapped(engine, *id)
        })
        .take(n)
        .collect();
    assert_eq!(found.len(), n, "{n} untapped Mountains");
    found
}

fn offered(engine: &Engine<RegistryLookup>) -> Vec<(ObjectId, u32)> {
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected priority, got {:?}", engine.pending())
    };
    legal.abilities.clone()
}

fn level_up(engine: &mut Engine<RegistryLookup>, p0: PlayerId, ability: u32, cost: usize) {
    let lands = mountains(engine, p0, cost);
    tap_mana_where(engine, p0, |id| lands.contains(&id));
    activate(engine, p0, alchemist_s_talent(), ability);
    pass_until(engine, stack_is_empty);
}

#[test]
fn alchemist_s_talent_levels_its_treasures_and_burns_each_opponent_for_treasure_spells() {
    let (p0, p1, p2) = (PlayerId::new(0), PlayerId::new(1), PlayerId::new(2));
    let granted = baylee_engine::choice::granted_ability(0);
    let mut engine = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[mountain(); 10])
        .hand(
            0,
            &[alchemist_s_talent(), lightning_bolt(), index::HILL_GIANT],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // "When this Class enters, create two tapped Treasure tokens."
    let lands = mountains(&engine, p0, 4);
    tap_mana_where(&mut engine, p0, |id| lands.contains(&id));
    cast_with_floating(&mut engine, p0, alchemist_s_talent());
    pass_until(&mut engine, stack_is_empty);
    let class = on_battlefield(&engine, p0, alchemist_s_talent()).expect("the Class is in play");
    let level = |e: &Engine<RegistryLookup>| e.state().object(class).unwrap().class_level();
    let made = treasures(&engine, p0);
    assert_eq!(made.len(), 2);
    assert!(
        made.iter().all(|t| is_tapped(&engine, *t)),
        "they enter tapped"
    );

    pass_until(&mut engine, |e| e.state().turn.active != p0);
    reach_their_main_phase(&mut engine, p0);
    let (spent, kept) = (made[0], made[1]);
    assert_eq!(level(&engine), 1);
    assert!(
        offered(&engine).contains(&(spent, 0)),
        "a Treasure's own ability"
    );
    assert!(
        !offered(&engine).contains(&(spent, granted)),
        "no two-mana ability before level 2"
    );

    // Level 2: Treasures you control have "{T}, Sacrifice this artifact:
    // Add two mana of any one color."
    level_up(&mut engine, p0, 0, 2);
    assert_eq!(level(&engine), 2);
    for treasure in [spent, kept] {
        assert!(offered(&engine).contains(&(treasure, 0)));
        assert!(offered(&engine).contains(&(treasure, granted)));
    }

    // Level 3, then a spell paid from lands alone: no Treasure mana, no damage.
    level_up(&mut engine, p0, 2, 5);
    assert_eq!(level(&engine), 3);
    let lands = mountains(&engine, p0, 1);
    tap_mana_where(&mut engine, p0, |id| lands.contains(&id));
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .expect("Lightning Bolt targets a player");
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 17, "the Bolt alone");
    assert_eq!(life_of(&engine, p2), 20, "no Treasure mana was spent");

    // The granted ability: the Treasure pays with itself, the mana arrives
    // without the stack, and the Class stays.
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: spent,
                ability_index: granted,
            },
        )
        .expect("the granted Treasure ability activates");
    if let Pending::ChooseColor { player, .. } = engine.pending().clone() {
        engine
            .apply(player, PlayerAction::ChooseColor(ManaColor::Red))
            .expect("red is one colour");
    }
    assert!(stack_is_empty(&engine), "a mana ability uses no stack");
    assert!(
        engine
            .state()
            .object(spent)
            .is_none_or(|o| o.zone != Zone::Battlefield)
    );
    assert_eq!(treasures(&engine, p0), vec![kept]);
    assert!(on_battlefield(&engine, p0, alchemist_s_talent()).is_some());
    let pool = &engine.state().players[0].mana_pool;
    assert_eq!((pool.available(ManaColor::Red), pool.total()), (2, 2));

    // Hill Giant (mana value 4) paid with that mana and two Mountains: four
    // damage to each opponent, both of them.
    let lands = mountains(&engine, p0, 2);
    tap_mana_where(&mut engine, p0, |id| lands.contains(&id));
    cast_with_floating(&mut engine, p0, index::HILL_GIANT);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, index::HILL_GIANT).is_some());
    assert_eq!(life_of(&engine, p1), 13);
    assert_eq!(life_of(&engine, p2), 16);
    assert_eq!(life_of(&engine, p0), 20, "not the caster");
}
