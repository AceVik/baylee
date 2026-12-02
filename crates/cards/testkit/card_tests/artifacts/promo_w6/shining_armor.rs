//! Shining Armor behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn shining_armor() -> CardIndex {
    card_index("090a5f76-206e-4b3b-bc1d-9c9706d9955d")
}

fn venerable_knight() -> CardIndex {
    card_index("ef027846-be81-4959-a6b5-56bd01b1e68a")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn shining_armor_flashes_attaches_to_knight_and_grants_toughness_and_vigilance() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                venerable_knight(),
                benalish_hero(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .hand(0, &[shining_armor()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    // P1 passes priority during P1's main phase; P0 flashes Shining Armor.
    engine
        .apply(p1, PlayerAction::PassPriority)
        .expect("P1 passes");

    let knight = on_battlefield(&engine, p0, venerable_knight()).expect("Knight on board");
    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("non-Knight Hero on board");

    let two_plains: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| two_plains.contains(&id));
    cast_with_floating(&mut engine, p0, shining_armor());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&knight));
    assert!(!options.contains(&hero), "ETB trigger targets only Knights");

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![knight],
                players: Vec::new(),
            },
        )
        .expect("attach to Knight");
    pass_until(&mut engine, stack_is_empty);

    let armor = on_battlefield(&engine, p0, shining_armor()).expect("Shining Armor on board");
    assert_eq!(
        engine.state().object(armor).unwrap().attached_to,
        Some(knight)
    );
    assert_eq!(pt(&engine, knight), (2, 3));
    assert!(keywords(&engine, knight).contains(KeywordSet::VIGILANCE));

    // On P0's turn, Equip {3} can move it to a non-Knight creature.
    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, shining_armor(), 0);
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

    assert_eq!(
        engine.state().object(armor).unwrap().attached_to,
        Some(hero)
    );
    assert_eq!(pt(&engine, hero), (1, 3));
    assert!(keywords(&engine, hero).contains(KeywordSet::VIGILANCE));
    assert_eq!(pt(&engine, knight), (2, 1));
}
