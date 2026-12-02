//! `Rally the Forces` — `{2}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rally_the_forces() -> CardIndex {
    card_index("4145c75d-d052-40d2-8ef4-0a08071582b8")
}

/// Oracle: "Attacking creatures get +1/+0 and gain first strike until end of turn."
#[test]
fn rally_the_forces_buffs_only_attackers_and_wins_first_strike_combat() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[rally_the_forces()])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_bears: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0 && o.card.is_some_and(|c| c.index == index::GRIZZLY_BEARS)
            })
        })
        .collect();
    let (bears_atk, bears_idle) = (own_bears[0], own_bears[1]);
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    partials_w1b_kit::declare_attack(&mut engine, &[bears_atk], p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );

    cast_from_hand(&mut engine, p0, rally_the_forces());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears_atk), (3, 2));
    assert!(keywords(&engine, bears_atk).contains(KeywordSet::FIRST_STRIKE));
    assert_eq!(pt(&engine, bears_idle), (2, 2));
    assert!(!keywords(&engine, bears_idle).contains(KeywordSet::FIRST_STRIKE));

    partials_w1b_kit::drive(
        &mut engine,
        |e| {
            e.state().turn.phase == Phase::SecondMain
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
        },
        |_, pending| match pending {
            Pending::ChooseBlockers { .. } => Some(PlayerAction::DeclareBlockers {
                blockers: vec![(opp_bears, bears_atk)],
            }),
            _ => None,
        },
    );

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, opp_bears),
        Zone::Graveyard
    );
    assert!(partials_w1b_kit::is_on_battlefield(&engine, bears_atk));
    assert_eq!(partials_w1b_kit::damage_on(&engine, bears_atk), 0);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears_atk), (2, 2));
    assert!(!keywords(&engine, bears_atk).contains(KeywordSet::FIRST_STRIKE));
}
