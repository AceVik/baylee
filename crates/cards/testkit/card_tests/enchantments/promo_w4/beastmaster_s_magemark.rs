//! Behavioral test for `cards/enchantments/auras/mv_3/beastmaster_s_magemark.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn beastmaster_s_magemark() -> CardIndex {
    card_index("f6889f57-2965-4a82-8556-fd91c6227058")
}

#[test]
fn beastmaster_s_magemark_buffs_enchanted_creatures_and_pumps_per_blocker() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                plains(),
                grizzly_bears(),
                serra_zealot(),
                llanowar_elves(),
            ],
        )
        .hand(0, &[beastmaster_s_magemark(), holy_strength()])
        .battlefield(1, &[plains(), grizzly_bears(), gray_ogre(), serra_angel()])
        .hand(1, &[holy_strength()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let zealot = on_battlefield(&engine, p0, serra_zealot()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let opp_angel = on_battlefield(&engine, p1, serra_angel()).unwrap();

    let forests = all_on_battlefield(&engine, p0, forest());
    tap_mana_where(&mut engine, p0, |id| forests.contains(&id));
    cast_with_floating(&mut engine, p0, beastmaster_s_magemark());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    cast_aura_on(&mut engine, p0, holy_strength(), zealot);
    assert_eq!(pt(&engine, bears), (3, 3), "enchanted Bears gets +1/+1");
    assert_eq!(
        pt(&engine, zealot),
        (3, 4),
        "other enchanted creature you control gets +1/+2 + Magemark +1/+1"
    );
    assert_eq!(pt(&engine, elves), (1, 1), "unenchanted Elves is unchanged");

    // Opponent's enchanted creature gets only Holy Strength (+1/+2), not Magemark.
    next_turn_main(&mut engine, p1);
    cast_aura_on(&mut engine, p1, holy_strength(), opp_angel);
    assert_eq!(
        pt(&engine, opp_angel),
        (5, 6),
        "Magemark checks ControlledByYou"
    );

    // P0 attacks with Bears (3/3); P1 blocks with two creatures -> Bears gets +2/+2 (5/5).
    next_turn_main(&mut engine, p0);
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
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
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(opp_bears, bears), (opp_ogre, bears)],
            },
        )
        .unwrap();
    loop {
        pass_until(&mut engine, |e| {
            e.state().turn.phase == Phase::SecondMain
                || matches!(e.pending(), Pending::ChooseNumber { .. })
        });
        if let Pending::ChooseNumber { player, min, .. } = engine.pending().clone() {
            engine
                .apply(player, PlayerAction::ChooseNumber(min))
                .unwrap();
        } else {
            break;
        }
    }
    assert!(
        on_battlefield(&engine, p0, grizzly_bears()).is_some(),
        "5/5 Bears survived 4 total power from double block"
    );
}
