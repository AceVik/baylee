//! `crates/cards/sets/2018/src/m19/sarkhan_fireblood.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("074cbe14-a0c8-4772-955a-b4052333d6ce")
}

#[test]
fn sarkhan_fireblood_all_three_abilities() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .hand(0, &[card(), gray_ogre(), gray_ogre(), volcanic_dragon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Red, 3);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let sarkhan = on_battlefield(&engine, p0, card()).expect("Sarkhan enters");

    // +1 (0): may discard a card; if you do, draw a card.
    let discarded = in_hand(&engine, p0, gray_ogre()).expect("ogre");
    let before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![discarded],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        before
    );
    assert_eq!(
        engine.state().object(discarded).unwrap().zone,
        Zone::Graveyard
    );

    // +1 (1): add two mana in any combination of colors, spend only to cast Dragon spells.
    cross_into_the_next_own_main(&mut engine, p0);
    float_mana(&mut engine, p0, ManaColor::Colorless, 2);
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // The remaining {2}{R}{R} cannot cast non-Dragon Gray Ogre ({2}{R}).
    let kept_ogre = in_hand(&engine, p0, gray_ogre()).expect("second ogre");
    let can_cast_ogre = matches!(
        engine.pending(),
        Pending::Priority { legal, .. } if legal.castable.contains(&kept_ogre)
    );
    assert!(!can_cast_ogre);

    float_mana(&mut engine, p0, ManaColor::Colorless, 2);
    cast_with_floating(&mut engine, p0, volcanic_dragon());
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, volcanic_dragon()).is_some());

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, sarkhan, 2);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    let dragons = tokens_of(&engine, p0);
    assert_eq!(dragons.len(), 4);
    assert_eq!(pt(&engine, dragons[0]), (5, 5));
    assert!(keywords(&engine, dragons[0]).contains(KeywordSet::FLYING));
}
