//! Tests for `Zektar Shrine Expedition` (`45bd5e97-f34e-47bc-ad21-da42d3444431`).
use super::*;
use baylee_core::generated::subtypes;

fn zektar_shrine_expedition() -> CardIndex {
    card_index("45bd5e97-f34e-47bc-ad21-da42d3444431")
}

#[test]
fn zektar_shrine_expedition_creates_7_1_haste_trample_token_and_exiles_it() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(651, forest())
        .battlefield(0, &[zektar_shrine_expedition(), forest(), forest()])
        .hand(0, &[forest(), forest(), rampant_growth()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let exp = on_battlefield(&engine, p0, zektar_shrine_expedition()).unwrap();
    let land1 = in_hand(&engine, p0, forest()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: land1 })
        .unwrap();
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    cast_from_hand(&mut engine, p0, rampant_growth());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected Rampant Growth search")
    };
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    w6_advance_to_turn_main(&mut engine, 3, p0);
    let land3 = in_hand(&engine, p0, forest()).unwrap();
    engine
        .apply(p0, PlayerAction::PlayLand { card: land3 })
        .unwrap();
    w6_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, exp, CounterKind::Quest), 3);

    activate(&mut engine, p0, zektar_shrine_expedition(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, zektar_shrine_expedition()).is_some());

    let tokens = w6_tokens(&engine, p0, subtypes::creature::ELEMENTAL);
    assert_eq!(tokens.len(), 1);
    let elem = tokens[0];
    assert_eq!(pt(&engine, elem), (7, 1));
    assert!(keywords(&engine, elem).contains(KeywordSet::HASTE | KeywordSet::TRAMPLE));

    attack_with_all(&mut engine, &[elem], p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 13);

    reach_their_main_phase(&mut engine, p1);
    assert!(w6_tokens(&engine, p0, subtypes::creature::ELEMENTAL).is_empty());
}
