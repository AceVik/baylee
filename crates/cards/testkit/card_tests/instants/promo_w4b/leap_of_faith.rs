//! `Leap of Faith` — `{2}{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn leap_of_faith() -> CardIndex {
    card_index("ecf0b5ad-5989-4b99-9552-c5a24504f983")
}

/// Oracle: "Target creature gains flying until end of turn. Prevent all damage that would be dealt to that creature this turn."
#[test]
fn leap_of_faith_grants_flying_and_prevents_combat_and_spell_damage_this_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[leap_of_faith()])
        .hand(1, &[lightning_bolt()])
        .battlefield(0, &[plains(), plains(), plains(), index::GRIZZLY_BEARS])
        .battlefield(1, &[mountain(), index::AZURE_DRAKE, index::MEMNITE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let drake = on_battlefield(&engine, p1, index::AZURE_DRAKE).unwrap();
    let mem = on_battlefield(&engine, p1, index::MEMNITE).unwrap();

    for id in [engine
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
        .collect::<Vec<_>>()]
    .concat()
    {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, leap_of_faith());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(keywords(&engine, bears).contains(KeywordSet::FLYING));

    partials_w1b_kit::declare_attack(&mut engine, &[bears], p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(mem, bears)],
                },
            )
            .is_err(),
        "non-flying Memnite cannot block flying Bears"
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(drake, bears)],
            },
        )
        .unwrap();

    // P1 also casts Lightning Bolt at Bears during Declare Blockers.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p1),
    );
    let p1_mtn = on_battlefield(&engine, p1, mountain()).unwrap();
    engine
        .apply(p1, PlayerAction::ActivateManaAbility { source: p1_mtn })
        .unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    aim_at(&mut engine, p1, bears);

    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });
    assert!(on_battlefield(&engine, p0, index::GRIZZLY_BEARS).is_some());
    assert_eq!(partials_w1b_kit::damage_on(&engine, bears), 0);
    assert_eq!(partials_w1b_kit::damage_on(&engine, drake), 2);

    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    assert!(!keywords(&engine, bears).contains(KeywordSet::FLYING));
}
