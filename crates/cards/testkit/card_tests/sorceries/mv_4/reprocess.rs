//! `cards/sorceries/mv_4/reprocess.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn reprocess() -> CardIndex {
    card_index("27177cb0-1670-488e-82be-4610da5a7de3")
}

/// Reprocess at its sacrifice question. Player 0 has a Gray Ogre, a Sol Ring,
/// a Forest and a Crusade, player 1 a Hill Giant. Returns the first three.
fn cast(revision: u16) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mine = [gray_ogre(), sol_ring(), forest()];
    let mut board = mine.to_vec();
    board.push(index::CRUSADE);
    let mut e = lk::game_at(
        revision,
        SEED,
        &board,
        &[index::HILL_GIANT],
        &[reprocess()],
        &[],
    );
    let able = mine.iter().map(|c| lk::obj(&e, lk::P0, *c)).collect();
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
    cast_with_floating(&mut e, lk::P0, reprocess());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    (e, able)
}

/// "Sacrifice any number of artifacts, creatures, and/or lands. Draw a card
/// for each permanent sacrificed this way." All three kinds, one or none; not
/// the enchantment and not the opponent's creature. Below revision 6 one was
/// the most.
#[test]
fn reprocess_draws_a_card_for_each_permanent_sacrificed() {
    for n in [3_usize, 1, 0] {
        let (mut e, able) = cast(RULES_REVISION);
        let Pending::ChooseCards {
            options, min, max, ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!((min, max), (0, 3), "any number");
        assert!(options.len() == 3 && able.iter().all(|c| options.contains(c)));
        let library = library_size(&e, lk::P0);
        e.apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: able[..n].to_vec(),
            },
        )
        .unwrap();
        lk::settle(&mut e);
        assert!(
            able[..n]
                .iter()
                .all(|c| lk::zone_of(&e, *c) == Zone::Graveyard)
        );
        assert!(
            able[n..]
                .iter()
                .all(|c| lk::zone_of(&e, *c) == Zone::Battlefield)
        );
        assert_eq!(library_size(&e, lk::P0), library - n);
        assert_eq!(lk::cards_in_hand(&e, lk::P0), n);
    }

    let (e, _) = cast(5);
    assert!(matches!(e.pending(), Pending::ChooseCards { max: 1, .. }));
}
