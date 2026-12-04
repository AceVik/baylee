use super::*;
use baylee_core::generated::index;
use baylee_engine::event::GameEvent;

#[test]
fn barishi_exiles_itself_then_shuffles_only_its_controllers_creature_cards() {
    let (controller, owner) = (PlayerId::new(0), PlayerId::new(1));
    let barishi = card_index("ffa93a79-7a10-4331-91de-eabbc4fee17e");
    let mut engine = Duel::new(SEED, forest())
        .hand(
            0,
            &[
                index::CONTROL_MAGIC,
                lightning_bolt(),
                grizzly_bears(),
                index::LLANOWAR_ELVES,
                plains(),
            ],
        )
        .hand(1, &[grizzly_bears()])
        .battlefield(0, &[island(), island(), island(), island(), mountain()])
        .battlefield(1, &[barishi])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, controller);

    let bears = hand_to_graveyard(&mut engine, controller, grizzly_bears());
    let elves = hand_to_graveyard(&mut engine, controller, index::LLANOWAR_ELVES);
    let noncreature = hand_to_graveyard(&mut engine, controller, plains());
    let other_bears = hand_to_graveyard(&mut engine, owner, grizzly_bears());
    let creature = on_battlefield(&engine, owner, barishi).unwrap();

    tap_all_mana_but(&mut engine, controller, Some(mountain()));
    cast_with_floating(&mut engine, controller, index::CONTROL_MAGIC);
    aim_at(&mut engine, controller, creature);
    pass_until(&mut engine, |e| at_rest(e, controller));
    assert_eq!(on_battlefield(&engine, controller, barishi), Some(creature));

    let library_before = library_size(&engine, controller);
    let since = engine.state().journal.last_seq();
    cast_from_hand(&mut engine, controller, lightning_bolt());
    aim_at(&mut engine, controller, creature);
    pass_until(&mut engine, |e| at_rest(e, controller));

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(owner))
            .contains(&creature)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(controller))
            .contains(&bears)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(controller))
            .contains(&elves)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(controller))
            .contains(&noncreature)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(owner))
            .contains(&other_bears)
    );
    assert_eq!(library_size(&engine, controller), library_before + 2);
    let events = engine.state().journal.entries();
    let exile = events
        .iter()
        .find(|entry| {
            entry.seq > since
                && matches!(entry.event, GameEvent::ZoneChanged { object, to, .. }
                if object == creature && to == Zone::Exile)
        })
        .expect("Barishi is exiled in its death trigger");
    let shuffled: Vec<_> = events
        .iter()
        .filter(|entry| {
            entry.seq > since
                && matches!(
                    entry.event,
                    GameEvent::Shuffled {
                        zone: Zone::Library,
                        ..
                    }
                )
        })
        .collect();
    assert_eq!(shuffled.len(), 1);
    assert!(shuffled[0].seq > exile.seq);
    assert!(
        matches!(shuffled[0].event, GameEvent::Shuffled { player, .. } if player == controller)
    );
}
