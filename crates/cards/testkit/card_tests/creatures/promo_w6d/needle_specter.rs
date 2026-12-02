//! Behavioral tests for Needle Specter.

#[allow(clippy::wildcard_imports)]
use super::*;

fn needle_specter() -> CardIndex {
    card_index("ea8acbd4-1ace-4634-9e88-7f91401d2b30")
}

#[test]
fn needle_specter_discards_cards_equal_to_combat_damage_dealt() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[needle_specter(), forest()])
        .battlefield(1, &[llanowar_elves()])
        .hand(0, &[giant_growth()])
        .hand(1, &[plains(), island(), swamp(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let specter = on_battlefield(&engine, p0, needle_specter()).expect("specter on board");
    assert!(keywords(&engine, specter).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, specter).contains(KeywordSet::WITHER));

    // Pump Needle Specter to 4/4 before combat so it deals 4 combat damage.
    cast_from_hand(&mut engine, p0, giant_growth());
    aim_at(&mut engine, p0, specter);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, specter), (4, 4));

    let blockers = attack_and_collect_blocks(&mut engine, specter, p1);
    assert!(blockers.is_empty(), "ground Elf cannot block Flying");
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected discard prompt");
    };
    assert_eq!(player, p1);
    assert_eq!((min, max), (4, 4));
    engine
        .apply(p1, PlayerAction::ChooseObjects { objects: options })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(engine.state().players[1].life, 16);
    assert!(engine.state().zones.list(ZoneLocation::Hand(p1)).is_empty());
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        4
    );
}
