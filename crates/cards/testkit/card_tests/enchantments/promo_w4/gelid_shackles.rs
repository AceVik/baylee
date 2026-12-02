//! Behavioral test for `cards/enchantments/snow/mv_1/gelid_shackles.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn gelid_shackles() -> CardIndex {
    card_index("45ca8431-befd-4542-9dd7-503bf1afaac5")
}

#[test]
fn gelid_shackles_forbids_blocking_and_activated_abilities_and_can_grant_defender() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), snow_covered_plains(), grizzly_bears()])
        .hand(0, &[gelid_shackles()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let shackles = cast_aura_on(&mut engine, p0, gelid_shackles(), elves);

    assert!(keywords(&engine, elves).contains(KeywordSet::CANT_BLOCK));
    // Activated abilities (even mana abilities) of enchanted creature can't be activated.
    assert!(
        engine
            .apply(p1, PlayerAction::ActivateManaAbility { source: elves })
            .is_err(),
        "CantActivate blocks enchanted creature's mana ability"
    );

    // Activate {S} (ability 3) on Gelid Shackles before combat -> Elves gains defender EOT.
    let snow_lands = all_on_battlefield(&engine, p0, snow_covered_plains());
    tap_mana_where(&mut engine, p0, |id| snow_lands.contains(&id));
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: shackles,
                ability_index: 3,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, elves).contains(KeywordSet::DEFENDER));

    // P0 attacks with Bears; enchanted Elves cannot block.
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
                    blockers: vec![(elves, bears)],
                },
            )
            .is_err(),
        "CANT_BLOCK prevents enchanted creature from blocking"
    );
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);

    // After end of turn, granted defender expires so on P1's turn Elves loses DEFENDER.
    next_turn_main(&mut engine, p1);
    assert!(
        !keywords(&engine, elves).contains(KeywordSet::DEFENDER),
        "defender duration expired at end of turn"
    );
}
