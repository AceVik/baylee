#[allow(clippy::wildcard_imports)]
use super::*;

fn telekinetic_sliver() -> CardIndex {
    card_index("31ec6a73-f742-4dc6-809d-28d3c461c2a0")
}

fn sidewinder_sliver() -> CardIndex {
    card_index("de8ccd32-f537-4a11-8dc4-e48836a0b139")
}

#[test]
fn telekinetic_sliver_grants_all_slivers_tap_permanent_ability() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[telekinetic_sliver(), sidewinder_sliver()])
        .battlefield(1, &[grizzly_bears(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tele = on_battlefield(&engine, p0, telekinetic_sliver()).expect("Telekinetic Sliver out");
    let side = on_battlefield(&engine, p0, sidewinder_sliver()).expect("Sidewinder Sliver out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    let land = on_battlefield(&engine, p1, plains()).expect("Plains out");

    for (source, target) in [(tele, bear), (side, land)] {
        let (_, ability_index) = priority_offer(&engine)
            .abilities
            .iter()
            .copied()
            .find(|(id, _)| *id == source)
            .expect("Sliver grants tap ability");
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
                    objects: vec![target],
                    players: vec![],
                },
            )
            .unwrap();
        pass_until(&mut engine, stack_is_empty);
    }

    assert!(is_tapped(&engine, tele));
    assert!(is_tapped(&engine, side));
    assert!(is_tapped(&engine, bear));
    assert!(is_tapped(&engine, land));
}
