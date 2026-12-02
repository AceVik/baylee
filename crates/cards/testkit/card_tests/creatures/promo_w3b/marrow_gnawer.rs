//! `crates/cards/sets/2004/src/chk/marrow_gnawer.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

fn marrow_gnawer() -> CardIndex {
    card_index("2b934761-5720-477b-94b7-d1d91dc581a6")
}

/// Marrow-Gnawer ({3}{B}{B} 2/3 Legendary Rat Rogue):
/// "All Rats have fear."
/// "{T}, Sacrifice a Rat: Create X 1/1 black Rat creature tokens, where X is
/// the number of Rats you control."
#[test]
fn marrow_gnawer_gives_all_rats_fear_and_sacrifices_a_rat_for_rat_tokens() {
    let mut e = lk::game(
        SEED,
        &[
            marrow_gnawer(),
            index::TYPHOID_RATS,
            index::TYPHOID_RATS,
            index::GRIZZLY_BEARS,
        ],
        &[index::TYPHOID_RATS, index::GRIZZLY_BEARS],
        &[],
        &[],
    );
    let gnawer = lk::obj(&e, lk::P0, marrow_gnawer());
    let my_rats = all_on_battlefield(&e, lk::P0, index::TYPHOID_RATS);
    let my_bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    let their_rat = lk::obj(&e, lk::P1, index::TYPHOID_RATS);
    let their_bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);

    // Static ability grants Fear to all Rats on both sides, not non-Rats.
    assert!(keywords(&e, gnawer).contains(KeywordSet::FEAR));
    assert!(keywords(&e, my_rats[0]).contains(KeywordSet::FEAR));
    assert!(keywords(&e, their_rat).contains(KeywordSet::FEAR));
    assert!(!keywords(&e, my_bears).contains(KeywordSet::FEAR));
    assert!(!keywords(&e, their_bears).contains(KeywordSet::FEAR));

    // Ability 1: {T}, Sacrifice a Rat -> menu offers only Rats you control.
    activate(&mut e, lk::P0, marrow_gnawer(), 1);
    let Pending::ChooseCards {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (1, 1));
    assert!(options.contains(&gnawer) && options.contains(&my_rats[0]));
    assert!(!options.contains(&my_bears), "non-Rat excluded");
    assert!(!options.contains(&their_rat), "opponent's Rat excluded");

    // Sacrifice one Typhoid Rats -> 2 Rats remain (Marrow-Gnawer + other Typhoid Rats) -> 2 tokens.
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![my_rats[0]],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, my_rats[0]), Zone::Graveyard);
    let rat_tokens: Vec<ObjectId> = e
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|id| {
            e.state().object(*id).is_some_and(|o| {
                o.controller == lk::P0
                    && o.token.is_some()
                    && o.characteristics()
                        .subtypes
                        .contains(subtypes::creature::RAT)
            })
        })
        .collect();
    assert_eq!(
        rat_tokens.len(),
        2,
        "created 2 Rat tokens for 2 remaining Rats"
    );
    for tok in rat_tokens {
        assert_eq!(pt(&e, tok), (1, 1));
        assert_eq!(
            e.state().object(tok).unwrap().characteristics().colors,
            ColorSet::of(Color::Black)
        );
        assert!(keywords(&e, tok).contains(KeywordSet::FEAR));
    }

    // Verify Fear in combat: green Bears cannot block remaining Typhoid Rats; black Rat can.
    let offer = lk::attack(&mut e, &[my_rats[1]]);
    assert!(!lk::may_block(&offer, their_bears, my_rats[1]));
    assert!(lk::may_block(&offer, their_rat, my_rats[1]));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
}
