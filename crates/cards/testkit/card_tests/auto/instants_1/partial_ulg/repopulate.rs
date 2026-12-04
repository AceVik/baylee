use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_engine::event::GameEvent;

#[test]
fn repopulate_shuffles_only_creature_cards_from_the_target_graveyard() {
    let repopulate = card_index("3a225d39-c1f8-4ab0-98ec-dad63bf268db");
    let (caster, target) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[forest(); 4],
        &[],
        &[repopulate, repopulate, grizzly_bears()],
        &[grizzly_bears(), llanowar_elves(), lightning_bolt()],
    );
    let other_bears = hand_to_graveyard(&mut engine, caster, grizzly_bears());
    let bears = hand_to_graveyard(&mut engine, target, grizzly_bears());
    let elves = hand_to_graveyard(&mut engine, target, llanowar_elves());
    let bolt = hand_to_graveyard(&mut engine, target, lightning_bolt());
    let original_size = library_size(&engine, target);

    tap_all_mana(&mut engine, caster);
    for matches in [2, 0] {
        let journal_before = engine.state().journal.entries().len();
        let before = library_size(&engine, target);
        cast_with_floating(&mut engine, caster, repopulate);
        engine
            .apply(caster, PlayerAction::ChoosePlayer(target))
            .unwrap();
        kit::resolve_the_stack(&mut engine, |_, _| None);

        assert_eq!(library_size(&engine, target), before + matches);
        let shuffles: Vec<_> = engine.state().journal.entries()[journal_before..]
            .iter()
            .filter_map(|entry| match entry.event {
                GameEvent::Shuffled {
                    player,
                    zone: Zone::Library,
                } => Some(player),
                _ => None,
            })
            .collect();
        assert_eq!(shuffles, [target]);
    }

    let library = engine.state().zones.list(ZoneLocation::Library(target));
    assert_eq!(library.len(), original_size + 2);
    assert!(library.contains(&bears) && library.contains(&elves));
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(target))
            .contains(&bolt)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(caster))
            .contains(&other_bears)
    );
}
