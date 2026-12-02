//! `Fires of Undeath` — `{2}{R}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn fires_of_undeath() -> CardIndex {
    card_index("205bcab6-8b6b-4d09-9890-0b7391d59788")
}

/// Oracle: "Fires of Undeath deals 2 damage to any target. Flashback {5}{B}"
#[test]
fn fires_of_undeath_deals_two_from_hand_and_exiles_after_flashback() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[fires_of_undeath()])
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
            ],
        )
        .battlefield(1, &[index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let fires = in_hand(&engine, p0, fires_of_undeath()).unwrap();

    // Cast from hand ({2}{R}) targeting Grizzly Bears.
    for id in engine.state().zones.list(ZoneLocation::Battlefield).clone() {
        if engine
            .state()
            .object(id)
            .is_some_and(|o| o.controller == p0 && o.card.is_some_and(|c| c.index == mountain()))
        {
            engine
                .apply(p0, PlayerAction::ActivateManaAbility { source: id })
                .unwrap();
        }
    }
    cast_with_floating(&mut engine, p0, fires_of_undeath());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, bears), Zone::Graveyard);
    assert_eq!(partials_w1b_kit::zone_of(&engine, fires), Zone::Graveyard);

    // Flashback from graveyard ({5}{B}) targeting P1 directly -> exiled after resolving.
    tap_all_mana(&mut engine, p0);
    engine
        .apply(p0, PlayerAction::CastSpell { card: fires })
        .unwrap();
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let slot = choose_cast_kind(&engine, CastModeKind::Flashback);
        engine.apply(p0, PlayerAction::ChooseMode(slot)).unwrap();
    }
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 18);
    assert_eq!(partials_w1b_kit::zone_of(&engine, fires), Zone::Exile);
}
