#[allow(clippy::wildcard_imports)]
use super::*;

fn screeching_sliver() -> CardIndex {
    card_index("88485575-e491-4ab7-a020-e52dd92ae085")
}

fn sidewinder_sliver() -> CardIndex {
    card_index("de8ccd32-f537-4a11-8dc4-e48836a0b139")
}

#[test]
fn screeching_sliver_grants_tap_mill_to_all_slivers() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[screeching_sliver(), sidewinder_sliver()])
        .battlefield(1, &[screeching_sliver()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let screech = on_battlefield(&engine, p0, screeching_sliver()).expect("Screeching Sliver out");
    let side = on_battlefield(&engine, p0, sidewinder_sliver()).expect("Sidewinder Sliver out");
    let lib_before = library_size(&engine, p1);

    for source in [screech, side] {
        let offer = priority_offer(&engine);
        let (_, ability_index) = offer
            .abilities
            .iter()
            .copied()
            .find(|(id, _)| *id == source)
            .expect("Sliver was granted tap-mill ability");
        engine
            .apply(
                p0,
                PlayerAction::ActivateAbility {
                    source,
                    ability_index,
                },
            )
            .unwrap();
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
    }

    assert_eq!(library_size(&engine, p1), lib_before - 2);
}
