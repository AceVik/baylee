//! `crates/cards/sets/2008/src/mor/rage_forger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rage_forger() -> CardIndex {
    card_index("669830ea-f55c-447a-aa3a-8965fa6d2a33")
}

fn fire_juggler() -> CardIndex {
    card_index("dd1b4235-f053-4c46-8993-ae8d7860a0f3")
}

#[test]
fn rage_forger_counters_other_shamans_and_pings_when_countered_creatures_attack() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[fire_juggler()])
            .hand(0, &[rage_forger()]),
    );
    let juggler = on_battlefield(&e, p0, fire_juggler()).expect("Juggler");
    float_all_mana(&mut e, p0, 3);
    cast_with_floating(&mut e, p0, rage_forger());
    pass_until(&mut e, stack_is_empty);

    let forger = on_battlefield(&e, p0, rage_forger()).expect("Rage Forger");
    assert_eq!(counters_on(&e, juggler, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, forger, CounterKind::P1P1), 0);

    cross_turn(&mut e, p0, p1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseAttackers { .. })
    });
    e.apply(
        p0,
        PlayerAction::DeclareAttackers {
            attackers: vec![
                (juggler, Defender::Player(p1)),
                (forger, Defender::Player(p1)),
            ],
        },
    )
    .unwrap();
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseTargets { .. })
    });
    choose_targets(&mut e, p0, vec![], vec![p1]);
    finish_combat(&mut e);

    assert_eq!(e.state().players[1].life, 14);
}
