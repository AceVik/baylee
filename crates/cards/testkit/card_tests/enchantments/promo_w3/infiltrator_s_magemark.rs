//! `cards/2005/src/psal/infiltrator_s_magemark.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn infiltrator_s_magemark() -> CardIndex {
    card_index("df82b67f-f685-4278-a108-f3689a3a121b")
}

/// `Infiltrator's Magemark` ({2}{U}, Enchantment — Aura):
/// Enchanted creatures you control get `+1/+1` and can only be blocked by
/// creatures with defender (`Wall of Swords` blocks, `Serra Angel` cannot).
#[test]
fn infiltrator_s_magemark_grants_plus_one_and_defender_only_evasion() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                grizzly_bears(),
                llanowar_elves(),
            ],
        )
        .battlefield(1, &[serra_angel(), wall_of_swords()])
        .hand(0, &[infiltrator_s_magemark()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let angel = on_battlefield(&engine, p1, serra_angel()).unwrap();
    let wall = on_battlefield(&engine, p1, wall_of_swords()).unwrap();

    cast_from_hand(&mut engine, p0, infiltrator_s_magemark());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (3, 3));
    assert_eq!(pt(&engine, elves), (1, 1), "unenchanted ally gets no buff");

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
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p1),
    );
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(angel, bears)],
                },
            )
            .is_err(),
        "Serra Angel lacks defender so it cannot block"
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(wall, bears)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
}
