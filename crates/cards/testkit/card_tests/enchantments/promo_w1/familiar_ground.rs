//! `cards/1997/src/vis/familiar_ground.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn familiar_ground() -> CardIndex {
    card_index("3b92c4dc-2605-42f4-a374-c3be4de3279e")
}

/// `Familiar Ground` ({2}{G}, Enchantment):
/// Each creature you control can't be blocked by more than one creature, while
/// your opponent's creatures can still be double-blocked.
#[test]
fn familiar_ground_caps_blockers_on_your_creatures_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                familiar_ground(),
                earth_elemental(),
                grizzly_bears(),
                llanowar_elves(),
            ],
        )
        .battlefield(1, &[grizzly_bears(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elemental = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    let p1_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let p1_ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();

    // P0 attacks with Earth Elemental -> P1 cannot double-block it.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elemental, Defender::Player(p1))],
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
                    blockers: vec![(p1_bears, elemental), (p1_ogre, elemental)],
                },
            )
            .is_err(),
        "Familiar Ground forbids blocking an attacker you control with two creatures"
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(p1_bears, elemental)],
            },
        )
        .expect("a single blocker is legal");
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
    assert!(on_battlefield(&engine, p0, earth_elemental()).is_some());

    // On P1's turn, P1 attacks with Gray Ogre -> P0 CAN double-block it (Familiar Ground helps P0 only).
    let p0_bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let p0_elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(p1_ogre, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseBlockers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(p0_bears, p1_ogre), (p0_elves, p1_ogre)],
            },
        )
        .expect("opponent's attackers are not protected by your Familiar Ground");
    loop {
        if engine.state().turn.phase == Phase::SecondMain && stack_is_empty(&engine) {
            break;
        }
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseNumber { player, min, .. } => {
                engine
                    .apply(player, PlayerAction::ChooseNumber(min))
                    .unwrap();
            }
            other => panic!("unexpected pending during combat: {other:?}"),
        }
    }
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
}
