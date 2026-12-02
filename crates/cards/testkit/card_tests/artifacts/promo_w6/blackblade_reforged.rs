//! Blackblade Reforged behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn blackblade_reforged() -> CardIndex {
    card_index("dca51281-fb21-45b6-beb4-1f13397caee2")
}

fn isamaru_hound_of_konda() -> CardIndex {
    card_index("cfb756dd-6fe1-430a-8f04-8b10cac62a86")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn blackblade_reforged_pumps_by_lands_and_cheaper_for_legendary_creatures() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                blackblade_reforged(),
                isamaru_hound_of_konda(),
                benalish_hero(),
                sol_ring(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .hand(0, &[mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let blade = on_battlefield(&engine, p0, blackblade_reforged()).expect("Blackblade on board");
    let isamaru = on_battlefield(&engine, p0, isamaru_hound_of_konda()).expect("Isamaru on board");
    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Benalish Hero on board");

    // Equip legendary creature {3}: only Isamaru (not nonlegendary Hero) is a legal target.
    let one_plains = on_battlefield(&engine, p0, plains()).expect("a Plains");
    let ring = on_battlefield(&engine, p0, sol_ring()).expect("Sol Ring");
    let tap_set = [one_plains, ring];
    tap_mana_where(&mut engine, p0, |id| tap_set.contains(&id));
    activate(&mut engine, p0, blackblade_reforged(), 0);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&isamaru));
    assert!(!options.contains(&hero));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![isamaru],
                players: Vec::new(),
            },
        )
        .expect("attach to Isamaru");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(blade).unwrap().attached_to,
        Some(isamaru)
    );
    assert_eq!(pt(&engine, isamaru), (7, 7), "2/2 + 5/5 for 5 lands");

    // Playing a 6th land updates the boost dynamically.
    play_land(&mut engine, p0, mountain());
    assert_eq!(pt(&engine, isamaru), (8, 8));

    // Next turn, pay Equip {7} (ability 1) to move onto nonlegendary Hero.
    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana_but(&mut engine, p0, one_plains);
    activate(&mut engine, p0, blackblade_reforged(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("attach to Benalish Hero");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(blade).unwrap().attached_to,
        Some(hero)
    );
    assert_eq!(pt(&engine, isamaru), (2, 2));
    assert_eq!(pt(&engine, hero), (7, 7), "1/1 + 6/6 for 6 lands");
}
