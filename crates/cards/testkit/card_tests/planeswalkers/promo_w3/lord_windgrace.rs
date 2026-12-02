//! `crates/cards/sets/2018/src/c18/lord_windgrace.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("38a55562-1e2d-4240-9454-219a4a25d38d")
}

#[test]
fn lord_windgrace_commander_loot_land_bonus_and_reanimate() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .commander(0, &[card()])
        .hand(0, &[forest(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Black, 2);
    float_mana(&mut engine, p0, ManaColor::Red, 1);
    float_mana(&mut engine, p0, ManaColor::Green, 2);
    let cmd = engine.state().zones.list(ZoneLocation::Command(p0))[0];
    engine
        .apply(p0, PlayerAction::CastSpell { card: cmd })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Discarding a land card draws 2 cards (net +1 to hand).
    let my_forest = in_hand(&engine, p0, forest()).expect("forest");
    let before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![my_forest],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        before + 1
    );

    // Discarding a nonland card draws only 1 card (net +0 to hand).
    cross_into_the_next_own_main(&mut engine, p0);
    let my_ogre = in_hand(&engine, p0, gray_ogre()).expect("ogre");
    let before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![my_ogre],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        before
    );

    // -3 returns up to two target land cards from graveyard to battlefield.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[my_forest]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(my_forest).unwrap().zone,
        Zone::Battlefield
    );
}

#[test]
fn lord_windgrace_ultimate_destroys_nonlands_and_creates_cat_warriors() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[card()])
        .battlefield(1, &[sol_ring(), serra_angel(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let windgrace = on_battlefield(&engine, p0, card()).expect("Windgrace");
    add_loyalty(&mut engine, p0, windgrace, 6);
    let ring = on_battlefield(&engine, p1, sol_ring()).expect("opp ring");
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    activate(&mut engine, p0, card(), 2);
    target_objects(&mut engine, p0, &[ring, angel]);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(ring).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().object(angel).unwrap().zone, Zone::Graveyard);
    assert!(on_battlefield(&engine, p1, forest()).is_some());
    let cats = tokens_of(&engine, p0);
    assert_eq!(cats.len(), 6);
    assert_eq!(pt(&engine, cats[0]), (2, 2));
    assert!(keywords(&engine, cats[0]).contains(KeywordSet::FORESTWALK));
}
