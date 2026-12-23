//! `cards/creatures/mv_2/soldevi_sage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn soldevi_sage() -> CardIndex {
    card_index("1f612df3-53b6-4317-9d63-1f903ee3f0c4")
}

/// "{T}, Sacrifice two lands: Draw three cards, then discard one of them." One
/// land does not pay; two different lands go, and only the three cards drawn
/// may be discarded, not the Ogre that was in hand. Below revision 6 there
/// was no ability.
#[test]
fn soldevi_sage_discards_one_of_the_three_cards_it_drew() {
    let one = lk::game_now(SEED, &[soldevi_sage(), forest(), sol_ring()], &[], &[], &[]);
    assert!(!lk::offered(&one, soldevi_sage(), lk::P0, 0));

    let mut e = lk::game_now(
        SEED,
        &[soldevi_sage(), forest(), island(), index::MOUNTAIN],
        &[],
        &[gray_ogre()],
        &[],
    );
    let sage = lk::obj(&e, lk::P0, soldevi_sage());
    let lands = [forest(), island()].map(|c| lk::obj(&e, lk::P0, c));
    let library = e.state().zones.list(ZoneLocation::Library(lk::P0)).clone();
    let top: Vec<ObjectId> = library[library.len() - 3..].to_vec();
    activate(&mut e, lk::P0, soldevi_sage(), 0);
    for land in lands {
        let Pending::ChooseCards {
            options, prompt, ..
        } = e.pending().clone()
        else {
            panic!("a land to sacrifice was expected, got {:?}", e.pending());
        };
        assert_eq!(prompt, ChoicePrompt::CostSacrifice);
        assert!(options.contains(&land) && !options.contains(&sage));
        e.apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![land],
            },
        )
        .unwrap();
    }
    assert!(lk::tapped(&e, sage));
    assert!(lands.iter().all(|l| lk::zone_of(&e, *l) == Zone::Graveyard));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (1, 1));
    assert!(
        options.len() == 3 && top.iter().all(|c| options.contains(c)),
        "one of them: {options:?}"
    );
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![top[0]],
        },
    )
    .unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, top[0]), Zone::Graveyard);
    assert_eq!(
        lk::cards_in_hand(&e, lk::P0),
        3,
        "the Ogre and two of the three"
    );

    let old = lk::game_at(
        5,
        SEED,
        &[soldevi_sage(), forest(), island()],
        &[],
        &[],
        &[],
    );
    assert!(!lk::offered(&old, soldevi_sage(), lk::P0, 0));
}
