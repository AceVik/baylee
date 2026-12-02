//! `Feast of Dreams` — `{1}{B}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn feast_of_dreams() -> CardIndex {
    card_index("e86870b1-4028-4111-9717-7005f86afe85")
}

/// Oracle: "Destroy target enchanted creature or enchantment creature."
#[test]
fn feast_of_dreams_destroys_enchanted_or_enchantment_creature_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[index::PACIFISM, feast_of_dreams(), feast_of_dreams()])
        .battlefield(0, &[plains(), plains(), swamp(), swamp(), swamp(), swamp()])
        .battlefield(
            1,
            &[
                index::LEAFCROWN_DRYAD,
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let dryad = on_battlefield(&engine, p1, index::LEAFCROWN_DRYAD).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // Enchant P1's Grizzly Bears with Pacifism, leaving Hill Giant unenchanted.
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
    cast_with_floating(&mut engine, p0, index::PACIFISM);
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    // First Feast destroys the enchantment creature Leafcrown Dryad; unenchanted Giant is excluded.
    let swamp_ids: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .is_some_and(|o| o.controller == p0 && o.card.is_some_and(|c| c.index == swamp()))
        })
        .collect();
    for id in &swamp_ids[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, feast_of_dreams());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&dryad));
    assert!(options.contains(&bears));
    assert!(!options.contains(&giant));
    aim_at(&mut engine, p0, dryad);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, index::LEAFCROWN_DRYAD).is_some());

    // Second Feast destroys enchanted Grizzly Bears.
    for id in &swamp_ids[2..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, feast_of_dreams());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, p1, index::HILL_GIANT).is_some());
}
