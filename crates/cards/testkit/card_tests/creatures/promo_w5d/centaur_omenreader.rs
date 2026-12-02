#[allow(clippy::wildcard_imports)]
use super::*;

fn centaur_omenreader() -> CardIndex {
    card_index("76b65b2a-9905-4857-806a-6dbcf195fc81")
}

#[test]
fn centaur_omenreader_reduces_creature_costs_only_while_tapped() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[centaur_omenreader(), forest(), forest()])
        .hand(0, &[aurochs()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let centaur = on_battlefield(&engine, p0, centaur_omenreader()).expect("Omenreader out");
    let aurochs_card = in_hand(&engine, p0, aurochs()).expect("Aurochs in hand");
    assert_eq!(pt(&engine, centaur), (3, 3));
    assert!(!is_tapped(&engine, centaur));
    assert_eq!(
        priority_offer(&engine).spell_reduction(aurochs_card, CastModeKind::Normal),
        0
    );

    let blockers = attack_and_collect_blocks(&mut engine, centaur, p1);
    assert!(blockers.is_empty());
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.state().turn.phase, Phase::SecondMain)
    });

    assert!(is_tapped(&engine, centaur));
    assert_eq!(
        priority_offer(&engine).spell_reduction(aurochs_card, CastModeKind::Normal),
        2
    );

    cast_from_hand(&mut engine, p0, aurochs());
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, aurochs()).is_some());
}
