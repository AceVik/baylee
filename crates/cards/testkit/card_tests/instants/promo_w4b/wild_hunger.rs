//! `Wild Hunger` — `{2}{G}` instant with flashback `{3}{R}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn wild_hunger() -> CardIndex {
    card_index("9d250088-d5f2-40ed-bdb7-a6decce0fb67")
}

/// Oracle: "Target creature gets +3/+1 and gains trample until end of turn. Flashback {3}{R}"
#[test]
fn wild_hunger_pumps_with_trample_then_flashes_back_and_tramples_combat() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[wild_hunger()])
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[index::ELITE_VANGUARD])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let opp_van = on_battlefield(&engine, p1, index::ELITE_VANGUARD).unwrap();

    let forest_ids: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == p0 && o.card.is_some_and(|c| c.index == forest()))
        })
        .collect();
    for id in forest_ids {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, wild_hunger());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (5, 3));
    assert!(keywords(&engine, bears).contains(KeywordSet::TRAMPLE));
    let hunger_gy = in_graveyard(&engine, p0, wild_hunger()).unwrap();

    let mtn_ids: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0 && o.card.is_some_and(|c| c.index == mountain())
            })
        })
        .collect();
    for id in mtn_ids {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    engine
        .apply(p0, PlayerAction::CastSpell { card: hunger_gy })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let fb = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p0, PlayerAction::ChooseMode(fb)).unwrap();
    }
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (8, 4));
    assert!(keywords(&engine, bears).contains(KeywordSet::TRAMPLE));
    assert_eq!(partials_w1b_kit::zone_of(&engine, hunger_gy), Zone::Exile);

    // Attack with 8/4 trample Bears into 2/1 Elite Vanguard -> 7 trample damage hits P1.
    partials_w1b_kit::declare_attack(&mut engine, &[bears], p1);
    partials_w1b_kit::drive(
        &mut engine,
        |e| {
            e.state().turn.phase == Phase::SecondMain
                && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
        },
        |_, pending| match pending {
            Pending::ChooseBlockers { .. } => Some(PlayerAction::DeclareBlockers {
                blockers: vec![(opp_van, bears)],
            }),
            _ => None,
        },
    );

    assert!(in_graveyard(&engine, p1, index::ELITE_VANGUARD).is_some());
    assert_eq!(life_of(&engine, p1), 13);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, bears), (2, 2));
    assert!(!keywords(&engine, bears).contains(KeywordSet::TRAMPLE));
}
