use super::*;
use baylee_engine::event::GameEvent;

#[test]
fn ancestral_knowledge_looks_privately_exiles_a_subset_and_orders_the_remainder() {
    let caster = PlayerId::new(0);
    let knowledge = card_index("2786f210-ec64-46ea-9a7f-b03759fb1dae");
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[knowledge])
        .battlefield(0, &[island(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, caster);

    let library = ZoneLocation::Library(caster);
    let before = engine.state().zones.list(library).clone();
    let top: Vec<_> = before.iter().rev().take(10).copied().collect();
    let since = engine.state().journal.last_seq();
    cast_from_hand(&mut engine, caster, knowledge);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards { .. } | Pending::Arrange { .. }
        )
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending()
    else {
        panic!("the player must choose cards to exile before ordering the rest");
    };
    assert_eq!((*player, *min, *max), (caster, 0, 10));
    assert_eq!(options, &top);
    assert!(
        !engine.state().journal.entries().iter().any(|entry| {
            entry.seq > since && matches!(entry.event, GameEvent::Revealed { .. })
        })
    );

    let exiled = vec![top[1], top[6]];
    engine
        .apply(
            caster,
            PlayerAction::ChooseObjects {
                objects: exiled.clone(),
            },
        )
        .unwrap();
    let Pending::Arrange {
        player,
        cards,
        prompt: ArrangePrompt::Order,
        ..
    } = engine.pending()
    else {
        panic!("expected a choice of order for the remaining cards");
    };
    assert_eq!(*player, caster);
    let remaining: Vec<_> = top
        .iter()
        .copied()
        .filter(|id| !exiled.contains(id))
        .collect();
    assert_eq!(cards, &remaining);
    let reordered: Vec<_> = remaining.into_iter().rev().collect();
    engine
        .apply(
            caster,
            PlayerAction::Arrange {
                piles: vec![reordered.clone()],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, caster));

    let mut expected = before[..before.len() - 10].to_vec();
    expected.extend(reordered.into_iter().rev());
    assert_eq!(engine.state().zones.list(library), &expected);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Exile(caster)),
        &exiled
    );
}
