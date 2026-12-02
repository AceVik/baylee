//! `cards/sets/2001/src/pls/meteor_crater.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn meteor_crater() -> CardIndex {
    card_index("ebddf68c-1b22-4313-83e1-13a5c1aec19e")
}

#[test]
fn meteor_crater_reads_only_colors_of_controlled_permanents() {
    let p0 = PlayerId::new(0);

    // 1. Only colorless own permanents (even with colored opponent permanents) -> makes no mana.
    let mut none = Duel::new(6_290, forest())
        .battlefield(0, &[meteor_crater(), forest(), sol_ring()])
        .battlefield(1, &[serra_angel(), gray_ogre()])
        .start();
    keep_mulligans(&mut none);
    reach_main_phase(&mut none, p0);

    let crater_none = on_battlefield(&none, p0, meteor_crater()).expect("crater deployed");
    assert!(priority_offer(&none).abilities.contains(&(crater_none, 0)));
    activate(&mut none, p0, meteor_crater(), 0);
    pass_until(&mut none, stack_is_empty);
    assert!(matches!(none.pending(), Pending::Priority { .. }));
    assert_eq!(none.state().players[0].mana_pool.total(), 0);

    // 2. One green permanent controlled -> adds {G} directly without prompting.
    let mut one = Duel::new(6_291, forest())
        .battlefield(0, &[meteor_crater(), llanowar_elves()])
        .battlefield(1, &[serra_angel()])
        .start();
    keep_mulligans(&mut one);
    reach_main_phase(&mut one, p0);

    activate(&mut one, p0, meteor_crater(), 0);
    pass_until(&mut one, stack_is_empty);
    assert!(matches!(one.pending(), Pending::Priority { .. }));
    assert_eq!(
        one.state().players[0].mana_pool.available(ManaColor::Green),
        1
    );
    assert_eq!(one.state().players[0].mana_pool.total(), 1);

    // 3. Multicolor own permanents + red opponent creature -> menu is strictly {W, U, G}.
    let mut many = Duel::new(6_292, forest())
        .battlefield(
            0,
            &[meteor_crater(), katara_the_fearless(), llanowar_elves()],
        )
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut many);
    reach_main_phase(&mut many, p0);

    let crater = on_battlefield(&many, p0, meteor_crater()).expect("crater deployed");
    activate(&mut many, p0, meteor_crater(), 0);
    let Pending::ChooseColor { options, .. } = many.pending().clone() else {
        panic!("expected ChooseColor, got {:?}", many.pending());
    };
    assert!(options.contains(&ManaColor::White));
    assert!(options.contains(&ManaColor::Blue));
    assert!(options.contains(&ManaColor::Green));
    assert!(!options.contains(&ManaColor::Red));
    assert!(!options.contains(&ManaColor::Colorless));
    assert_eq!(options.len(), 3);

    many.apply(p0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    assert_eq!(
        many.state().players[0].mana_pool.available(ManaColor::Blue),
        1
    );
    assert!(is_tapped(&many, crater));
}
