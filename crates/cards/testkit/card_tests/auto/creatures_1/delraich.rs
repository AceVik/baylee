use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

#[test]
fn delraich_sacrifices_three_distinct_black_creatures_you_control_to_cast() {
    let delraich = card_index("38f9e766-a2ad-437b-a38c-d6f3ffd261fb");
    let zombie = card_index("e0fefaf0-da20-4d58-8db7-019dba16c780");
    let bear = grizzly_bears();
    let p0 = lk::P0;
    let short = lk::game(SEED, &[zombie, zombie, bear], &[zombie], &[delraich], &[]);
    let ineligible = in_hand(&short, p0, delraich).unwrap();
    assert!(!priority_offer(&short).castable.contains(&ineligible));

    let mut engine = lk::game(
        SEED,
        &[zombie, zombie, zombie, bear],
        &[zombie],
        &[delraich],
        &[],
    );
    let spell = in_hand(&engine, p0, delraich).unwrap();
    let own_bear = lk::obj(&engine, p0, bear);
    let enemy_zombie = lk::obj(&engine, lk::P1, zombie);
    let mut remaining: Vec<_> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            let object = engine.state().object(id).unwrap();
            object.controller == p0 && object.card.is_some_and(|card| card.index == zombie)
        })
        .collect();
    let sacrificed = remaining.clone();
    assert_eq!(remaining.len(), 3);

    cast_with_floating(&mut engine, p0, delraich);
    if matches!(engine.pending(), Pending::ChooseCastMode { .. }) {
        let alternative = choose_cast_kind(&engine, CastModeKind::Alternative(0));
        engine
            .apply(p0, PlayerAction::ChooseMode(alternative))
            .unwrap();
    }
    while !remaining.is_empty() {
        let Pending::ChooseCards {
            player,
            options,
            min: 1,
            max: 1,
            prompt: ChoicePrompt::CostSacrifice,
            ..
        } = engine.pending()
        else {
            panic!("expected the next sacrifice payment");
        };
        assert_eq!(*player, p0);
        assert_eq!(options, &remaining);
        let object = remaining.remove(0);
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![object],
                },
            )
            .unwrap();
    }
    let state = engine.state();
    assert!(state.object(spell).unwrap().alt_cast);
    assert_eq!(state.object(spell).unwrap().zone, Zone::Stack);
    assert!(
        sacrificed
            .iter()
            .all(|&id| state.zones.contains(id, ZoneLocation::Graveyard(p0)))
    );
    assert!(state.zones.contains(own_bear, ZoneLocation::Battlefield));
    assert!(
        state
            .zones
            .contains(enemy_zombie, ZoneLocation::Battlefield)
    );
    lk::settle(&mut engine);
    assert_eq!(on_battlefield(&engine, p0, delraich), Some(spell));
}
