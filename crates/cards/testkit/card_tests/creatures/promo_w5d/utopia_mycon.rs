#[allow(clippy::wildcard_imports)]
use super::*;

fn utopia_mycon() -> CardIndex {
    card_index("492dafd8-0393-4151-845c-d9ca10bda03e")
}

#[test]
fn utopia_mycon_creates_saproling_and_sacrifices_it_for_any_mana() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[utopia_mycon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mycon = on_battlefield(&engine, p0, utopia_mycon()).expect("Utopia Mycon out");
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 7 && e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
    });
    assert_eq!(
        counters_on(&engine, mycon, baylee_cards_dsl::counters::SPORE),
        3
    );

    activate(&mut engine, p0, utopia_mycon(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        counters_on(&engine, mycon, baylee_cards_dsl::counters::SPORE),
        0
    );

    let saproling = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .find(|id| {
            let o = engine.state().object(*id).unwrap();
            o.controller == p0 && o.card.is_none()
        })
        .expect("Saproling token created");
    assert_eq!(pt(&engine, saproling), (1, 1));

    activate(&mut engine, p0, utopia_mycon(), 2);
    if let Pending::ChooseCards { options, .. } = engine.pending().clone() {
        assert!(options.contains(&saproling));
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![saproling],
                },
            )
            .unwrap();
    }
    let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseColor for Saproling mana ability");
    };
    assert_eq!(options.len(), 5);
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();

    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Red),
        1
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .all(|&id| id != saproling)
    );
}
