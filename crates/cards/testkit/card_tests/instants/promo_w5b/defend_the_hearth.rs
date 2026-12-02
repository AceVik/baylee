//! `Defend the Hearth` — `{1}{G}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn defend_the_hearth() -> CardIndex {
    card_index("1dd64972-5713-4c25-b7a5-a35a56886ef4")
}

/// Oracle: "Prevent all combat damage that would be dealt to players this turn."
#[test]
fn defend_the_hearth_prevents_combat_damage_to_players_but_not_creatures_or_spells() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[defend_the_hearth()])
        .hand(1, &[lightning_bolt()])
        .battlefield(0, &[forest(), forest(), index::ELITE_VANGUARD])
        .battlefield(1, &[mountain(), index::GRIZZLY_BEARS, index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let opp_bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let opp_giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    partials_w1b_kit::declare_attack(&mut engine, &[opp_bears, opp_giant], p0);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    cast_from_hand(&mut engine, p0, defend_the_hearth());
    pass_until(&mut engine, stack_is_empty);

    // Block Grizzly Bears with Elite Vanguard (creature combat damage is NOT prevented),
    // leave Hill Giant unblocked (player combat damage IS prevented).
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(vanguard, opp_bears)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p1)
    });

    assert!(in_graveyard(&engine, p0, index::ELITE_VANGUARD).is_some());
    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert_eq!(life_of(&engine, p0), 20, "Hill Giant dealt 0 combat damage");

    // Noncombat spell damage to P0 still resolves normally.
    let mtn = on_battlefield(&engine, p1, mountain()).unwrap();
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 17);
}
