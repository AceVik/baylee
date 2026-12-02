//! Behavioral test for `cards/enchantments/auras/mv_3/pillory_of_the_sleepless.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pillory_of_the_sleepless() -> CardIndex {
    card_index("74776491-29c3-46e6-989b-cf9a00bbfcef")
}

#[test]
fn pillory_of_the_sleepless_stops_combat_and_drains_enchanted_creatures_controller() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), swamp(), grizzly_bears()])
        .hand(0, &[pillory_of_the_sleepless()])
        .battlefield(1, &[serra_angel()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let opp_angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    cast_aura_on(&mut engine, p0, pillory_of_the_sleepless(), opp_angel);

    assert!(keywords(&engine, opp_angel).contains(KeywordSet::CANT_ATTACK));
    assert!(keywords(&engine, opp_angel).contains(KeywordSet::CANT_BLOCK));

    // P0 attacks with Bears: P1's enchanted Serra Angel cannot block.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(opp_angel, bears)],
                },
            )
            .is_err()
    );

    // P1's Turn 2 upkeep: granted trigger makes P1 lose 1 life, and Angel cannot attack.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    assert_eq!(
        life_of(&engine, p1),
        17,
        "2 combat from Bears + 1 upkeep life loss"
    );
    assert_eq!(
        life_of(&engine, p0),
        20,
        "Aura controller does not lose life"
    );
    let Pending::ChooseAttackers { attackers, .. } = engine.pending().clone() else {
        panic!("expected P1 DeclareAttackers");
    };
    assert!(
        !attackers.contains(&opp_angel),
        "enchanted Angel cannot attack"
    );
}
