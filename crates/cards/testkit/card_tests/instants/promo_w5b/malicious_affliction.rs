//! `Malicious Affliction` — `{B}{B}` instant with morbid.

#[allow(clippy::wildcard_imports)]
use super::*;

fn malicious_affliction() -> CardIndex {
    card_index("18f22cc4-e10b-4af0-9c1f-d7d15dbcce63")
}

/// Oracle: "Morbid — When you cast this spell, if a creature died this turn, you may copy Malicious Affliction and may choose a new target for the copy.
/// Destroy target nonblack creature."
#[test]
fn malicious_affliction_copies_on_morbid_and_excludes_black_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .hand(0, &[lightning_bolt(), malicious_affliction()])
        .battlefield(0, &[mountain(), swamp(), swamp()])
        .battlefield(
            1,
            &[
                index::LLANOWAR_ELVES,
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::SCATHE_ZOMBIES,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p1, index::LLANOWAR_ELVES).unwrap();
    let bears = on_battlefield(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();
    let zombie = on_battlefield(&engine, p1, index::SCATHE_ZOMBIES).unwrap();

    // Kill Llanowar Elves to turn on Morbid.
    let mtn = on_battlefield(&engine, p0, mountain()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    // Cast Malicious Affliction targeting Bears -> Morbid cast trigger copies and retargets Hill Giant.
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
    for id in swamp_ids {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, malicious_affliction());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&bears) && options.contains(&giant));
    assert!(!options.contains(&zombie), "black creature excluded");
    aim_at(&mut engine, p0, bears);

    partials_w1b_kit::drive(&mut engine, stack_is_empty, |_, pending| match pending {
        Pending::YesNo {
            prompt: YesNoPrompt::MayDo,
            ..
        } => Some(PlayerAction::YesNo(true)),
        Pending::ChooseTargets { options, .. } => {
            assert!(options.contains(&giant));
            assert!(!options.contains(&zombie));
            Some(PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            })
        }
        _ => None,
    });

    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, p1, index::HILL_GIANT).is_some());
    assert!(on_battlefield(&engine, p1, index::SCATHE_ZOMBIES).is_some());
}
