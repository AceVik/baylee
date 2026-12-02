//! Behavioral test for `cards/enchantments/mv_4/reverence.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn reverence() -> CardIndex {
    card_index("60963292-2dee-4b1c-9c1c-c35cf8ea3496")
}

#[test]
fn reverence_forbids_creatures_with_power_two_or_less_from_attacking_you() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[reverence()])
        .battlefield(1, &[grizzly_bears(), serra_angel(), forest()])
        .hand(1, &[giant_growth()])
        .start();
    keep_mulligans(&mut engine);

    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let opp_angel = on_battlefield(&engine, p1, serra_angel()).unwrap();

    // 1. On Turn 2 combat: 4/4 Serra Angel can attack, 2/2 Grizzly Bears cannot.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    let Pending::ChooseAttackers { attackers, .. } = engine.pending().clone() else {
        panic!("expected P1 ChooseAttackers");
    };
    assert!(attackers.contains(&opp_angel));
    assert!(!attackers.contains(&opp_bears));
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareAttackers {
                    attackers: vec![(opp_bears, Defender::Player(p0))],
                },
            )
            .is_err()
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(opp_angel, Defender::Player(p0))],
            },
        )
        .unwrap();

    // 2. Pumping Bears to 5/5 on Turn 4 main lets it attack on Turn 4 combat.
    next_turn_main(&mut engine, p1);
    cast_from_hand(&mut engine, p1, giant_growth());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![opp_bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(opp_bears, Defender::Player(p0))],
            },
        )
        .expect("5/5 pumped Bears can now attack past Reverence");
}
