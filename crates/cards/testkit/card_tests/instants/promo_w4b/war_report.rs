//! `War Report` — `{3}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn war_report() -> CardIndex {
    card_index("45dfb358-cd16-468e-bc89-ff17c6e244c1")
}

/// Oracle: "You gain life equal to the number of creatures on the battlefield plus the number of artifacts on the battlefield."
#[test]
fn war_report_counts_all_creatures_plus_all_artifacts_including_artifact_creatures() {
    let p0 = PlayerId::new(0);
    // Battlefield across both players:
    // - Creatures (4): Grizzly Bears, Ornithopter, Elite Vanguard, Darksteel Gargoyle
    // - Artifacts (3): Sol Ring, Ornithopter, Darksteel Gargoyle
    // - Lands / Enchantments (ignored): 4 Plains, 1 Island
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[war_report()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                index::GRIZZLY_BEARS,
                sol_ring(),
                ornithopter(),
            ],
        )
        .battlefield(
            1,
            &[island(), index::ELITE_VANGUARD, index::DARKSTEEL_GARGOYLE],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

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
    cast_with_floating(&mut engine, p0, war_report());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        life_of(&engine, p0),
        27,
        "4 creatures + 3 artifacts = +7 life"
    );
}
