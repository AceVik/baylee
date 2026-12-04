use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

#[test]
fn seasoned_tactician_exiles_four_to_prevent_only_one_hit_from_the_chosen_source() {
    let tactician_card = card_index("d7c2f27c-8c82-4283-a17d-f979ee636542");
    let mut engine = lk::game(
        SEED,
        &[
            tactician_card,
            index::PESTILENCE,
            plains(),
            plains(),
            plains(),
            swamp(),
            swamp(),
        ],
        &[index::PESTILENCE, swamp()],
        &[],
        &[],
    );
    let tactician = lk::obj(&engine, lk::P0, tactician_card);
    let mine = lk::obj(&engine, lk::P0, index::PESTILENCE);
    let theirs = lk::obj(&engine, lk::P1, index::PESTILENCE);
    let library = engine.state().zones.list(ZoneLocation::Library(lk::P0));
    let top = library[library.len() - 4..].to_vec();
    let fifth = library[library.len() - 5];
    tap_all_mana_but(&mut engine, lk::P0, Some(swamp()));
    kit::activate_object(&mut engine, lk::P0, tactician, 0);
    assert!(
        top.iter()
            .all(|&card| lk::zone_of(&engine, card) == Zone::Exile)
    );
    assert_eq!(lk::zone_of(&engine, fifth), Zone::Library);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseDamageSource { .. })
    });
    let Pending::ChooseDamageSource {
        player,
        options,
        choice,
        ..
    } = engine.pending()
    else {
        unreachable!("waited for the source choice");
    };
    assert_eq!(*player, lk::P0);
    assert!(options.iter().any(|source| source.object == theirs));
    let selected = *options.iter().find(|source| source.object == mine).unwrap();
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseDamageSource {
                choice: *choice,
                source: selected,
            },
        )
        .unwrap();
    kit::resolve_the_stack(&mut engine, |_, _| None);

    engine.apply(lk::P0, PlayerAction::PassPriority).unwrap();
    tap_all_mana(&mut engine, lk::P1);
    kit::activate_object(&mut engine, lk::P1, theirs, 1);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(lk::life(&engine, lk::P0), 19);
    assert_eq!(lk::life(&engine, lk::P1), 19);

    tap_all_mana(&mut engine, lk::P0);
    kit::activate_object(&mut engine, lk::P0, mine, 1);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(lk::life(&engine, lk::P0), 19);
    assert_eq!(lk::life(&engine, lk::P1), 18);

    kit::activate_object(&mut engine, lk::P0, mine, 1);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_eq!(lk::life(&engine, lk::P0), 18);
    assert_eq!(lk::life(&engine, lk::P1), 17);
}
