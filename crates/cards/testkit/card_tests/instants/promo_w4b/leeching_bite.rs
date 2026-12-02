//! `Leeching Bite` — `{1}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn leeching_bite() -> CardIndex {
    card_index("42e4a55b-12c8-4ad0-a27d-28bbdbb06940")
}

/// Oracle: "Target creature gets +1/+1 until end of turn. Another target creature gets -1/-1 until end of turn."
#[test]
fn leeching_bite_buffs_first_target_and_shrinks_another_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[leeching_bite()])
        .battlefield(0, &[forest(), forest(), index::GRIZZLY_BEARS])
        .battlefield(1, &[index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let vanguard = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();

    cast_from_hand(&mut engine, p0, leeching_bite());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected first target prompt, got {:?}", engine.pending());
    };
    assert!(options.contains(&bears) && options.contains(&vanguard));
    aim_at(&mut engine, p0, bears);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected second target prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        options,
        vec![vanguard],
        "first target excluded for 'another'"
    );
    aim_at(&mut engine, p0, vanguard);

    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, bears), (3, 3));
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, vanguard),
        Zone::Graveyard
    );

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (2, 2));
}

#[test]
fn leeching_bite_cannot_target_single_creature_twice() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[leeching_bite()])
        .battlefield(0, &[forest(), forest(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let card = in_hand(&engine, p0, leeching_bite()).unwrap();
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority, got {:?}", engine.pending());
    };
    assert!(!legal.castable.contains(&card));
}
