//! `crates/cards/sets/1997/src/tmp/mana_severance.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn mana_severance() -> CardIndex {
    card_index("34c66f52-dcbf-4d0a-bf7f-cb294bd93e9c")
}

/// Mana Severance ({1}{U}) searches your library for any number of land cards
/// (never nonland cards), exiles the chosen ones, leaves unchosen lands in the
/// library, and shuffles.
#[test]
fn mana_severance_searches_for_any_number_of_lands_and_exiles_them() {
    let p0 = PlayerId::new(0);
    // Backing library of creatures so only the three seeded lands match.
    let mut engine = Duel::new(4020, index::GRIZZLY_BEARS)
        .battlefield(0, &[island(), island()])
        .hand(
            0,
            &[mana_severance(), plains(), mountain(), swamp(), sol_ring()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_plains = hand_to_library_top(&mut engine, p0, plains());
    let lib_mountain = hand_to_library_top(&mut engine, p0, mountain());
    let lib_swamp = hand_to_library_top(&mut engine, p0, swamp());
    let lib_ring = hand_to_library_top(&mut engine, p0, sol_ring());
    let lib_before = library_size(&engine, p0);

    cast_from_hand(&mut engine, p0, mana_severance());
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
    } = engine.pending().clone()
    else {
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(player, p0);
    assert_eq!(prompt, ChoicePrompt::SearchLibrary);
    assert_eq!((min, max), (0, 3));
    assert_eq!(options.len(), 3);
    assert!(options.contains(&lib_plains));
    assert!(options.contains(&lib_mountain));
    assert!(options.contains(&lib_swamp));
    assert!(
        !options.contains(&lib_ring),
        "nonland cards are not offered by Mana Severance"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![lib_plains, lib_mountain],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(exiled(&engine, p0, plains()), 1);
    assert_eq!(exiled(&engine, p0, mountain()), 1);
    assert_eq!(exiled(&engine, p0, swamp()), 0);
    assert_eq!(
        engine.state().object(lib_swamp).map(|o| o.zone),
        Some(Zone::Library),
        "unchosen land remains in the library"
    );
    assert_eq!(library_size(&engine, p0), lib_before - 2);
    assert!(in_graveyard(&engine, p0, mana_severance()).is_some());
}
