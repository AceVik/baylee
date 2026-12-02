#[allow(clippy::wildcard_imports)]
use super::*;

#[test]
fn piper_s_melody_shuffles_chosen_creatures_or_zero_targets_into_your_library() {
    let mut e = prepared(
        &[
            index::PIPER_S_MELODY,
            index::PIPER_S_MELODY,
            index::GRIZZLY_BEARS,
            index::SAVANNAH_LIONS,
            index::FOREST,
            index::ISLAND,
            index::MOUNTAIN,
        ],
        &[],
        &[],
    );
    let bears = hand_to_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    let lions = hand_to_graveyard(&mut e, P0, index::SAVANNAH_LIONS);
    let _extra =
        kit1::replace_library(&mut e, P0, &[index::FOREST, index::ISLAND, index::MOUNTAIN]);
    e.refresh_offer();
    let before_lib = kit1::library_of(&e, P0).len();
    cast_from_hand(&mut e, P0, index::PIPER_S_MELODY);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![bears],
            players: vec![],
        },
    )
    .unwrap();
    let seq_before = e.state().journal.last_seq();
    pass_until(&mut e, stack_is_empty);
    assert_eq!(kit2::zone_of(&e, bears), Zone::Library);
    assert_eq!(kit2::zone_of(&e, lions), Zone::Graveyard);
    assert_eq!(kit1::library_of(&e, P0).len(), before_lib + 1);
    assert!(
        e.state().journal.entries()[seq_before as usize..]
            .iter()
            .any(|en| matches!(en.event, GameEvent::Shuffled { player, .. } if player == P0)),
        "you shuffle after returning creatures"
    );

    // Zero targets still shuffles your library!
    cast_from_hand(&mut e, P0, index::PIPER_S_MELODY);
    e.apply(
        P0,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![],
        },
    )
    .unwrap();
    let seq2 = e.state().journal.last_seq();
    pass_until(&mut e, stack_is_empty);
    assert!(
        e.state().journal.entries()[seq2 as usize..]
            .iter()
            .any(|en| matches!(en.event, GameEvent::Shuffled { player, .. } if player == P0)),
        "0 targets still shuffles"
    );
}
