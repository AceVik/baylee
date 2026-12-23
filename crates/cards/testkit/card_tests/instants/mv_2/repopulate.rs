//! `cards/instants/mv_2/repopulate.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn repopulate() -> CardIndex {
    card_index("3a225d39-c1f8-4ab0-98ec-dad63bf268db")
}

/// "Shuffle all creature cards from target player's graveyard into that
/// player's library." The other cards of that graveyard stay, and so does the
/// other player's graveyard.
#[test]
fn repopulate_shuffles_the_creature_cards_of_the_target_alone() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[repopulate(), gray_ogre()],
        &[gray_ogre(), index::HILL_GIANT, lightning_bolt(), forest()],
    );
    let mine = hand_to_graveyard(&mut e, lk::P0, gray_ogre());
    let creatures: Vec<ObjectId> = [gray_ogre(), index::HILL_GIANT]
        .iter()
        .map(|c| hand_to_graveyard(&mut e, lk::P1, *c))
        .collect();
    let others: Vec<ObjectId> = [lightning_bolt(), forest()]
        .iter()
        .map(|c| hand_to_graveyard(&mut e, lk::P1, *c))
        .collect();
    e.refresh_offer();
    let library = library_size(&e, lk::P1);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, lk::P0, repopulate());
    lk::aim_player(&mut e, lk::P1);
    lk::settle(&mut e);
    assert_eq!(library_size(&e, lk::P1), library + 2);
    assert!(
        creatures
            .iter()
            .all(|c| lk::zone_of(&e, *c) == Zone::Library)
    );
    assert!(
        others
            .iter()
            .chain([&mine])
            .all(|c| lk::zone_of(&e, *c) == Zone::Graveyard)
    );
}

/// "Cycling {2}": the one thing the card did below revision 6, where it could
/// not be cast to any effect.
#[test]
fn repopulate_cycles_for_two() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[], &[repopulate()], &[]);
        lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 2)]);
        activate(&mut e, lk::P0, repopulate(), 0);
        assert!(in_graveyard(&e, lk::P0, repopulate()).is_some());
        lk::settle(&mut e);
        assert!(in_hand(&e, lk::P0, forest()).is_some());
    }
}
