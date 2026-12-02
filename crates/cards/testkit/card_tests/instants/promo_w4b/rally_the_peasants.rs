//! `Rally the Peasants` — `{2}{W}` instant with flashback `{2}{R}`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rally_the_peasants() -> CardIndex {
    card_index("3f0a0a15-613a-4864-9309-a340dc4cf94d")
}

/// Oracle: "Creatures you control get +2/+0 until end of turn. Flashback {2}{R}"
#[test]
fn rally_the_peasants_pumps_own_creatures_then_flashes_back_and_exiles() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[rally_the_peasants()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                mountain(),
                mountain(),
                mountain(),
                index::GRIZZLY_BEARS,
                index::ELITE_VANGUARD,
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let own_van = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    let plains_ids: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == p0 && o.card.is_some_and(|c| c.index == plains()))
        })
        .collect();
    for id in plains_ids {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, rally_the_peasants());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, own_bears), (4, 2));
    assert_eq!(pt(&engine, own_van), (4, 1));
    assert_eq!(pt(&engine, opp_bears), (2, 2));
    let rally_gy = in_graveyard(&engine, p0, rally_the_peasants()).unwrap();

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
        .apply(p0, PlayerAction::CastSpell { card: rally_gy })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let fb = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p0, PlayerAction::ChooseMode(fb)).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, own_bears), (6, 2));
    assert_eq!(pt(&engine, own_van), (6, 1));
    assert_eq!(pt(&engine, opp_bears), (2, 2));
    assert_eq!(partials_w1b_kit::zone_of(&engine, rally_gy), Zone::Exile);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, own_bears), (2, 2));
    assert_eq!(pt(&engine, own_van), (2, 1));
}
