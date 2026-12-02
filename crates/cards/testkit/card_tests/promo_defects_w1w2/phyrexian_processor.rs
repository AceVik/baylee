#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn phyrexian_processor_remembers_paid_life_and_retains_token_size_under_removal() {
    let mut e = prepared(&[index::PHYREXIAN_PROCESSOR, index::SHATTER], &[], &[]);
    cast_from_hand(&mut e, P0, index::PHYREXIAN_PROCESSOR);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    e.apply(P0, PlayerAction::ChooseNumber(7)).unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::life(&e, P0), 13);

    let proc = on_battlefield(&e, P0, index::PHYREXIAN_PROCESSOR).unwrap();
    let idx = kit1::offered(&e, proc)[0];
    kit1::activate_object(&mut e, P0, proc, idx);
    // Destroy Phyrexian Processor before token creation resolves -> LKI size 7/7!
    cast_from_hand(&mut e, P0, index::SHATTER);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![proc],
            players: vec![],
        },
    )
    .unwrap();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, proc), Zone::Graveyard);
    let tokens: Vec<ObjectId> = e
        .state()
        .battlefield_seen()
        .filter(|id| {
            e.state()
                .object(*id)
                .is_some_and(|o| o.controller == P0 && o.card.is_none())
        })
        .collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(kit2::power_toughness(&e, tokens[0]), (7, 7));
}
