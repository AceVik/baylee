//! `cards/artifacts/.../sai_of_the_shinobi.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sai_of_the_shinobi() -> CardIndex {
    card_index("ec57dcb8-127f-4922-a9f9-5227db1751a9")
}

/// Grants `+1/+1`, may auto-attach whenever a creature you control enters
/// (never an opponent's creature), and also supports manual Equip `{2}`.
#[test]
fn sai_of_the_shinobi_may_attach_on_your_creature_entry_and_equips() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[sai_of_the_shinobi(), forest(), forest(), forest()])
        .battlefield(1, &[forest()])
        .hand(0, &[llanowar_elves(), llanowar_elves()])
        .hand(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sai = on_battlefield(&engine, p0, sai_of_the_shinobi()).expect("Sai on board");

    // 1. Cast first Llanowar Elves -> Sai triggers, accept attach -> 2/2.
    let first_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| first_land.contains(&id));
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let first_elf = on_battlefield(&engine, p0, llanowar_elves()).expect("first Elf on board");
    assert_eq!(
        engine.state().object(sai).unwrap().attached_to,
        Some(first_elf)
    );
    assert_eq!(pt(&engine, first_elf), (2, 2));

    // 2. Opponent casting Llanowar Elves does NOT trigger Sai.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, llanowar_elves());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(sai).unwrap().attached_to,
        Some(first_elf)
    );

    // 3. Back on p0 turn: cast second Elf and decline auto-attach -> Equip {2} moves it.
    assert!(walk_to_own_main(&mut engine, p0));
    let second_land: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(1).collect();
    tap_mana_where(&mut engine, p0, |id| second_land.contains(&id));
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(sai).unwrap().attached_to,
        Some(first_elf)
    );
    let both = all_on_battlefield(&engine, p0, llanowar_elves());
    let second_elf = both
        .into_iter()
        .find(|&id| id != first_elf)
        .expect("second Elf on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, sai_of_the_shinobi(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![second_elf],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(sai).unwrap().attached_to,
        Some(second_elf)
    );
    assert_eq!(pt(&engine, first_elf), (1, 1));
    assert_eq!(pt(&engine, second_elf), (2, 2));
}
