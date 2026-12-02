#[allow(clippy::wildcard_imports)]
use super::*;

fn sporoloth_ancient() -> CardIndex {
    card_index("071e15b5-6d21-4695-9ad0-69f40eb8f4ef")
}

#[test]
fn sporoloth_ancient_accumulates_spore_counters_and_creates_saproling() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[sporoloth_ancient()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ancient = on_battlefield(&engine, p0, sporoloth_ancient()).expect("Ancient out");
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 5 && e.state().turn.phase == Phase::FirstMain && stack_is_empty(e)
    });
    assert_eq!(
        counters_on(&engine, ancient, baylee_cards_dsl::counters::SPORE),
        2
    );

    let (_, ability_index) = priority_offer(&engine)
        .abilities
        .iter()
        .copied()
        .find(|(id, _)| *id == ancient)
        .expect("Sporoloth Ancient offers granted Saproling ability");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: ancient,
                ability_index,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        counters_on(&engine, ancient, baylee_cards_dsl::counters::SPORE),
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
            o.controller == p0
                && o.card.is_none()
                && o.characteristics()
                    .subtypes
                    .contains(baylee_core::generated::subtypes::creature::SAPROLING)
        })
        .expect("1/1 green Saproling created");
    assert_eq!(pt(&engine, saproling), (1, 1));
    reach_their_main_phase(&mut engine, p1);
    assert!(on_battlefield(&engine, p0, sporoloth_ancient()).is_some());
}
