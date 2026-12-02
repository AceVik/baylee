//! `crates/cards/sets/2018/src/m19/sarkhan_dragonsoul.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("c2c1e44c-2a19-466f-a6d5-4cb71a940b86")
}

#[test]
fn sarkhan_dragonsoul_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[card()])
        .battlefield(1, &[serra_angel(), llanowar_elves()])
        .hand(0, &[volcanic_dragon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sarkhan = on_battlefield(&engine, p0, card()).expect("Sarkhan");
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    let elf = on_battlefield(&engine, p1, llanowar_elves()).expect("opp elf");
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 19);
    assert_eq!(engine.state().object(angel).unwrap().damage, 1);
    assert_eq!(engine.state().object(elf).unwrap().zone, Zone::Graveyard);

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    target_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 15);

    cross_into_the_next_own_main(&mut engine, p0);
    let dragon = hand_to_library_top(&mut engine, p0, volcanic_dragon());
    add_loyalty(&mut engine, p0, sarkhan, 5);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![dragon],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(dragon).unwrap().zone,
        Zone::Battlefield
    );
}
