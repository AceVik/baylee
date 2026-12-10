//! Bifurcate (MMQ #230), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

fn bifurcate() -> CardIndex {
    card_index("f21ec455-aaf6-4842-aea2-69a7fd99b80f")
}

#[test]
fn bifurcate_resolves_the_found_vesuvas_entry_choice_before_shuffling() {
    let mut engine = lk::game_at_with(
        baylee_core::preset::RULES_REVISION,
        SEED,
        &[index::COURSER_OF_KRUPHIX, forest()],
        &[vesuva()],
        &[
            bifurcate(),
            index::ANIMATE_LAND,
            island(),
            vesuva(),
            forest(),
        ],
        &[],
        |engine| {
            assert!(matches!(
                engine.pending(),
                Pending::ChooseTargets {
                    player: lk::P1,
                    min: 0,
                    ..
                }
            ));
            lk::aim(engine, &[], &[]);
        },
    );
    let animated = lk::obj(&engine, lk::P1, vesuva());
    let model = lk::obj(&engine, lk::P0, forest());
    let library = kit::replace_library(&mut engine, lk::P0, &[island(), vesuva(), forest()]);
    let found = library[1];

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut engine, lk::P0, index::ANIMATE_LAND, &[animated], &[]);
    let start = engine.state().journal.entries().len();
    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut engine, lk::P0, bifurcate());
    lk::aim(&mut engine, &[animated], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending()
    else {
        panic!("expected a library search, got {:?}", engine.pending());
    };
    assert_eq!(
        (*player, *min, *max, *prompt),
        (lk::P0, 0, 1, ChoicePrompt::SearchLibrary)
    );
    assert_eq!(
        options.as_slice(),
        &[found],
        "a matching permanent can be a land card"
    );
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![found],
            },
        )
        .unwrap();

    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending()
    else {
        panic!(
            "Vesuva chooses its copy during entry, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((*player, *min, *max), (lk::P0, 0, 1));
    assert!(options.contains(&model));
    assert!(engine.state().library_top_revealed(lk::P0));
    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(lk::P0))
            .last(),
        Some(&library[0])
    );
    assert!(
        !engine.state().journal.entries()[start..]
            .iter()
            .any(|entry| {
                matches!(
                    entry.event,
                    GameEvent::Shuffled {
                        player: lk::P0,
                        zone: Zone::Library
                    }
                )
            })
    );
    lk::aim(&mut engine, &[model], &[]);
    lk::settle(&mut engine);

    assert_eq!(on_battlefield(&engine, lk::P0, vesuva()), Some(found));
    assert!(is_tapped(&engine, found));
    let events = &engine.state().journal.entries()[start..];
    let enters = events.iter().position(|entry| matches!(entry.event,
        GameEvent::ZoneChanged { object, from: Zone::Library, to: Zone::Battlefield, .. } if object == found
    )).unwrap();
    let shuffles: Vec<_> = events
        .iter()
        .enumerate()
        .filter_map(|(i, entry)| {
            matches!(
                entry.event,
                GameEvent::Shuffled {
                    player: lk::P0,
                    zone: Zone::Library
                }
            )
            .then_some(i)
        })
        .collect();
    assert_eq!(shuffles.len(), 1);
    assert!(enters < shuffles[0]);
}

#[test]
fn bifurcate_uses_a_name_changed_in_response_and_allows_no_find() {
    let mut engine = lk::game_now(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[
            bifurcate(),
            index::TRUE_POLYMORPH,
            index::GRIZZLY_BEARS,
            index::HILL_GIANT,
        ],
        &[],
    );
    let target = lk::obj(&engine, lk::P1, index::GRIZZLY_BEARS);
    let model = lk::obj(&engine, lk::P1, index::HILL_GIANT);
    let library = kit::replace_library(
        &mut engine,
        lk::P0,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
    );
    let start = engine.state().journal.entries().len();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut engine, lk::P0, bifurcate());
    lk::aim(&mut engine, &[target], &[]);
    lk::float(&mut engine, lk::P0, &[(ManaColor::Blue, 6)]);
    cast_with_floating(&mut engine, lk::P0, index::TRUE_POLYMORPH);
    lk::aim(&mut engine, &[target], &[]);
    lk::aim(&mut engine, &[model], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending()
    else {
        panic!("expected a library search, got {:?}", engine.pending());
    };
    assert_eq!(
        (*player, *min, *max, *prompt),
        (lk::P0, 0, 1, ChoicePrompt::SearchLibrary)
    );
    assert_eq!(options.as_slice(), &[library[1]]);
    engine
        .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut engine);

    let events = &engine.state().journal.entries()[start..];
    assert_eq!(
        events
            .iter()
            .filter(|entry| matches!(
                entry.event,
                GameEvent::Shuffled {
                    player: lk::P0,
                    zone: Zone::Library
                }
            ))
            .count(),
        1
    );
    for card in library {
        assert_eq!(engine.state().object(card).unwrap().zone, Zone::Library);
    }
}

/// `COMPAT(rules_revision 1)`: below it the card is the stub that revision
/// encoded for training (`crates/cards/src/legacy`), with no ability.
#[test]
fn below_revision_1_bifurcate_is_its_stub() {
    let old = baylee_cards::by_index_at(index::BIFURCATE, 0).expect("a pool card");
    assert!(old.abilities.is_empty());
    let now = baylee_cards::by_index_at(index::BIFURCATE, baylee_core::preset::RULES_REVISION)
        .expect("a pool card");
    assert!(!now.abilities.is_empty());
}
