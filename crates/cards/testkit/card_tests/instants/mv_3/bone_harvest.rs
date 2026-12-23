//! `cards/instants/mv_3/bone_harvest.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{GRIZZLY_BEARS, HILL_GIANT};
use baylee_core::preset::RULES_REVISION;

fn bone_harvest() -> CardIndex {
    card_index("0cc38d20-5ae8-413a-9f26-ff13cd92f24c")
}

/// Bone Harvest cast by player 0 at its target question, with a Grizzly Bears,
/// a Hill Giant, a Gray Ogre and a Forest in player 0's graveyard and a
/// Grizzly Bears in player 1's.
struct Cast {
    e: Engine<RegistryLookup>,
    creatures: Vec<ObjectId>,
    max: u32,
}

fn cast(revision: u16) -> Cast {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[],
        &[],
        &[
            bone_harvest(),
            GRIZZLY_BEARS,
            HILL_GIANT,
            gray_ogre(),
            forest(),
        ],
        &[GRIZZLY_BEARS],
    );
    let creatures: Vec<ObjectId> = [GRIZZLY_BEARS, HILL_GIANT, gray_ogre()]
        .iter()
        .map(|c| hand_to_graveyard(&mut e, lk::P0, *c))
        .collect();
    hand_to_graveyard(&mut e, lk::P0, forest());
    hand_to_graveyard(&mut e, lk::P1, GRIZZLY_BEARS);
    e.refresh_offer();
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, lk::P0, bone_harvest());
    let Pending::ChooseTargets { options, max, .. } = e.pending().clone() else {
        panic!("a target choice was expected, got {:?}", e.pending());
    };
    assert!(
        options.len() == 3 && creatures.iter().all(|c| options.contains(c)),
        "creature cards, from your graveyard: {options:?}"
    );
    Cast { e, creatures, max }
}

/// "Put any number of target creature cards from your graveyard on top of your
/// library. Draw a card at the beginning of the next turn's upkeep." Two of
/// three go up, in the order their owner gives, and the upper one is drawn.
/// Below revision 6 one card was the most.
#[test]
fn bone_harvest_puts_two_creature_cards_on_top_and_draws_the_upper_one() {
    let Cast {
        mut e,
        creatures,
        max,
    } = cast(RULES_REVISION);
    assert!(max >= 3, "any number");
    let library = library_size(&e, lk::P0);
    lk::aim(&mut e, &creatures[..2], &[]);
    pass_until(&mut e, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::Arrange { .. })
    });
    if let Pending::Arrange { player, cards, .. } = e.pending().clone() {
        assert_eq!(player, lk::P0);
        assert!(cards.len() == 2 && creatures[..2].iter().all(|c| cards.contains(c)));
        e.apply(
            lk::P0,
            PlayerAction::Arrange {
                piles: vec![vec![creatures[1], creatures[0]]],
            },
        )
        .unwrap();
        lk::settle(&mut e);
    } else {
        panic!("two cards on one library are put in an order");
    }
    assert_eq!(library_size(&e, lk::P0), library + 2);
    assert_eq!(lk::zone_of(&e, creatures[2]), Zone::Graveyard);

    let hand = lk::cards_in_hand(&e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::cards_in_hand(&e, lk::P0), hand + 1);
    assert_eq!(lk::zone_of(&e, creatures[1]), Zone::Hand, "the upper one");
    assert_eq!(lk::zone_of(&e, creatures[0]), Zone::Library);

    assert_eq!(cast(5).max, 1);
}

/// "Any number" is none, too: the card is still drawn a turn later.
#[test]
fn bone_harvest_without_a_target_still_draws() {
    let Cast {
        mut e, creatures, ..
    } = cast(RULES_REVISION);
    lk::aim(&mut e, &[], &[]);
    lk::settle(&mut e);
    assert!(
        creatures
            .iter()
            .all(|c| lk::zone_of(&e, *c) == Zone::Graveyard)
    );
    let hand = lk::cards_in_hand(&e, lk::P0);
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::cards_in_hand(&e, lk::P0), hand + 1);
}
