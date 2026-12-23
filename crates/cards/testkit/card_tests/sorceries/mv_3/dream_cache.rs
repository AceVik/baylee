//! `cards/sorceries/mv_3/dream_cache.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;

fn dream_cache() -> CardIndex {
    card_index("81338d64-8fc3-41ac-afc8-e2a79df1159b")
}

/// Casts Dream Cache at `revision` with a Gray Ogre and a Lightning Bolt left
/// in hand and stops at the first question after the draw.
fn cast(revision: u16) -> (Engine<RegistryLookup>, [ObjectId; 2]) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[],
        &[],
        &[dream_cache(), gray_ogre(), lightning_bolt()],
        &[],
    );
    let kept = [gray_ogre(), lightning_bolt()].map(|c| in_hand(&e, lk::P0, c).unwrap());
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, lk::P0, dream_cache());
    pass_until(&mut e, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCastMode { .. } | Pending::ChooseCards { .. }
        )
    });
    (e, kept)
}

/// "Draw three cards, then put two cards from your hand both on top of your
/// library or both on the bottom of your library." Either way the two go
/// together, in an order you choose, and may be cards that were in hand
/// before. Below revision 6 they could only go on top.
#[test]
fn dream_cache_puts_two_cards_on_top_or_on_the_bottom() {
    for bottom in [false, true] {
        let (mut e, [ogre, bolt]) = cast(RULES_REVISION);
        assert_eq!(lk::cards_in_hand(&e, lk::P0), 5, "three were drawn");
        let Pending::ChooseCastMode { player, .. } = e.pending().clone() else {
            panic!("top or bottom was expected, got {:?}", e.pending());
        };
        assert_eq!(player, lk::P0);
        e.apply(lk::P0, PlayerAction::ChooseMode(usize::from(bottom)))
            .unwrap();
        let library = library_size(&e, lk::P0);
        let Pending::ChooseCards { min, max, .. } = e.pending() else {
            panic!("the two cards were expected, got {:?}", e.pending());
        };
        assert_eq!((*min, *max), (2, 2));
        e.apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![ogre, bolt],
            },
        )
        .unwrap();
        if let Pending::Arrange { player, .. } = e.pending().clone() {
            assert_eq!(player, lk::P0, "their order is yours");
            e.apply(
                lk::P0,
                PlayerAction::Arrange {
                    piles: vec![vec![ogre, bolt]],
                },
            )
            .unwrap();
        }
        lk::settle(&mut e);
        let after = e.state().zones.list(ZoneLocation::Library(lk::P0)).clone();
        assert_eq!(after.len(), library + 2);
        let end = if bottom {
            &after[..2]
        } else {
            &after[after.len() - 2..]
        };
        assert!(end.contains(&ogre) && end.contains(&bolt), "{bottom}");
        assert_eq!(lk::cards_in_hand(&e, lk::P0), 3);
        assert!(in_graveyard(&e, lk::P0, dream_cache()).is_some());
    }

    let (e, _) = cast(5);
    assert!(
        matches!(e.pending(), Pending::ChooseCards { .. }),
        "nothing but the top was offered"
    );
}
