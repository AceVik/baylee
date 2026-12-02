//! `crates/cards/sets/2007/src/lrw/burrenton_forge_tender.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn burrenton_forge_tender() -> CardIndex {
    card_index("70bb275b-3458-4690-a50f-b231fbf0bccb")
}

#[test]
fn burrenton_forge_tender_has_pro_red_and_prevents_chosen_red_source() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[burrenton_forge_tender()])
            .hand(1, &[lightning_bolt()]),
    );
    let tender = on_battlefield(&e, p0, burrenton_forge_tender()).expect("Forge-Tender");
    reach_their_main_phase(&mut e, p1);
    float_all_mana(&mut e, p1, 3);

    cast_with_floating(&mut e, p1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", e.pending());
    };
    assert!(!options.contains(&tender));
    choose_targets(&mut e, p1, vec![], vec![p0]);
    let bolt = *e
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .expect("Bolt on stack");
    e.apply(p1, PlayerAction::PassPriority).unwrap();

    activate(&mut e, p0, burrenton_forge_tender(), 1);
    pass_until(&mut e, |eng| {
        matches!(eng.pending(), Pending::ChooseDamageSource { .. })
    });
    let Pending::ChooseDamageSource {
        choice, options, ..
    } = e.pending().clone()
    else {
        unreachable!();
    };
    let source = options
        .into_iter()
        .find(|s| s.object == bolt)
        .expect("Bolt offered as red source");
    e.apply(p0, PlayerAction::ChooseDamageSource { choice, source })
        .unwrap();
    pass_until(&mut e, stack_is_empty);

    assert_eq!(
        e.state().object(tender).expect("sacrificed").zone,
        Zone::Graveyard
    );
    assert_eq!(e.state().players[0].life, 20);
}
