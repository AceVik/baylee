//! Behavioral test for `cards/enchantments/auras/mv_3/fencer_s_magemark.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fencer_s_magemark() -> CardIndex {
    card_index("5f08f79e-bbbe-4af0-ade6-9ad006a5a0d3")
}

#[test]
fn fencer_s_magemark_grants_plus_one_and_first_strike_only_to_your_enchanted_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                plains(),
                grizzly_bears(),
                gray_ogre(),
                llanowar_elves(),
            ],
        )
        .hand(0, &[fencer_s_magemark(), holy_strength()])
        .battlefield(1, &[plains(), gray_ogre(), grizzly_bears()])
        .hand(1, &[holy_strength()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();

    let mtns = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| mtns.contains(&id));
    cast_with_floating(&mut engine, p0, fencer_s_magemark());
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
    cast_aura_on(&mut engine, p0, holy_strength(), ogre);

    assert_eq!(pt(&engine, bears), (3, 3));
    assert!(keywords(&engine, bears).contains(KeywordSet::FIRST_STRIKE));
    assert_eq!(pt(&engine, ogre), (4, 5));
    assert!(keywords(&engine, ogre).contains(KeywordSet::FIRST_STRIKE));
    assert_eq!(pt(&engine, elves), (1, 1));
    assert!(!keywords(&engine, elves).contains(KeywordSet::FIRST_STRIKE));

    // Opponent's enchanted creature gets only Holy Strength, not Magemark.
    next_turn_main(&mut engine, p1);
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    cast_aura_on(&mut engine, p1, holy_strength(), opp_ogre);
    assert_eq!(pt(&engine, opp_ogre), (3, 4));
    assert!(!keywords(&engine, opp_ogre).contains(KeywordSet::FIRST_STRIKE));

    // Bears (3/3 First Strike) kills blocking P1 2/2 Bears without taking regular combat damage.
    next_turn_main(&mut engine, p0);
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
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
                blockers: vec![(opp_bears, bears)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p1, grizzly_bears()).is_some());
}
