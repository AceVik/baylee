//! `crates/cards/sets/2005/src/rav/greater_mossdog.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn greater_mossdog() -> CardIndex {
    card_index("aedc3e69-3163-4b8d-97b2-0ad92f28a6dc")
}

/// Greater Mossdog ({3}{G} 3/3 Plant Dog):
/// "Dredge 3 (If you would draw a card, you may mill three cards instead. If
/// you do, return this card from your graveyard to your hand.)"
#[test]
fn greater_mossdog_dredge_3_mills_three_to_return_or_may_be_declined() {
    for dredge in [true, false] {
        let mut e = lk::game(
            SEED + u64::from(dredge),
            &[],
            &[],
            &[greater_mossdog(), index::REACH_THROUGH_MISTS],
            &[],
        );
        let mossdog = in_hand(&e, lk::P0, greater_mossdog()).unwrap();
        bury(&mut e, &[mossdog]);
        let lib_before = library_size(&e, lk::P0);

        lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
        cast_with_floating(&mut e, lk::P0, index::REACH_THROUGH_MISTS);
        pass_until(&mut e, |e| {
            matches!(
                e.pending(),
                Pending::ChooseCards {
                    prompt: ChoicePrompt::Dredge,
                    ..
                }
            )
        });
        let Pending::ChooseCards {
            options, min, max, ..
        } = e.pending().clone()
        else {
            unreachable!()
        };
        assert_eq!((min, max), (0, 1));
        assert_eq!(options, vec![mossdog]);

        let choice = if dredge { vec![mossdog] } else { vec![] };
        e.apply(lk::P0, PlayerAction::ChooseObjects { objects: choice })
            .unwrap();
        lk::settle(&mut e);

        if dredge {
            assert_eq!(lk::zone_of(&e, mossdog), Zone::Hand);
            assert_eq!(library_size(&e, lk::P0), lib_before - 3);
        } else {
            assert_eq!(lk::zone_of(&e, mossdog), Zone::Graveyard);
            assert_eq!(library_size(&e, lk::P0), lib_before - 1);
            assert_eq!(hand_size(&e, lk::P0), 1);
        }
    }
}
