//! `crates/cards/sets/1996/src/mir/ancestral_memories.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn ancestral_memories() -> CardIndex {
    card_index("95a2802a-2621-40c3-84f8-51e8aad7b6f0")
}

/// Ancestral Memories ({2}{U}{U}{U}): privately looks at the top seven cards
/// of your library, puts two into your hand, and puts the other five into your
/// graveyard.
#[test]
fn ancestral_memories_puts_two_of_top_seven_into_hand_and_five_into_graveyard() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(4004, forest())
        .battlefield(0, &[island(); 5])
        .hand(
            0,
            &[
                ancestral_memories(),
                plains(),
                swamp(),
                mountain(),
                sol_ring(),
                counterspell(),
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let seeded = [
        hand_to_library_top(&mut engine, p0, plains()),
        hand_to_library_top(&mut engine, p0, swamp()),
        hand_to_library_top(&mut engine, p0, mountain()),
        hand_to_library_top(&mut engine, p0, sol_ring()),
        hand_to_library_top(&mut engine, p0, counterspell()),
        hand_to_library_top(&mut engine, p0, index::GRIZZLY_BEARS),
        hand_to_library_top(&mut engine, p0, index::HILL_GIANT),
    ];
    let lib_before = library_size(&engine, p0);
    let journal_before = engine.state().journal.len();

    cast_from_hand(&mut engine, p0, ancestral_memories());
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
    assert_eq!((min, max), (2, 2));
    assert_eq!(prompt, ChoicePrompt::PutIntoHand);
    assert_eq!(options.len(), 7);
    for id in seeded {
        assert!(
            options.contains(&id),
            "top seven card {id:?} must be offered"
        );
    }

    let keep = [seeded[3], seeded[5]];
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: keep.to_vec(),
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(library_size(&engine, p0), lib_before - 7);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 2);
    for id in keep {
        assert_eq!(engine.state().object(id).map(|o| o.zone), Some(Zone::Hand));
    }
    for id in seeded.into_iter().filter(|id| !keep.contains(id)) {
        assert_eq!(
            engine.state().object(id).map(|o| o.zone),
            Some(Zone::Graveyard),
            "unchosen card {id:?} goes to graveyard"
        );
    }
    assert!(in_graveyard(&engine, p0, ancestral_memories()).is_some());
    assert!(
        !engine.state().journal.entries()[journal_before..]
            .iter()
            .any(|e| matches!(e.event, GameEvent::Revealed { .. })),
        "looking at the top seven does not reveal any card"
    );
}
