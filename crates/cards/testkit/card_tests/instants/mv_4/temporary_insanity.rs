//! `cards/instants/mv_4/temporary_insanity.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn temporary_insanity() -> CardIndex {
    card_index("4f9c66f9-f5d4-499d-9325-e779e6612bca")
}

/// Player 0 has three cards in the graveyard, and player 1 a tapped 2/2, a
/// 3/3 and a 1/1.
fn board() -> (Engine<RegistryLookup>, [ObjectId; 3]) {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[gray_ogre(), index::HILL_GIANT, index::LLANOWAR_ELVES],
        &[temporary_insanity(), forest(), forest(), forest()],
        &[],
    );
    for _ in 0..3 {
        lk::into_graveyard(&mut e, lk::P0, forest());
    }
    let theirs = [gray_ogre(), index::HILL_GIANT, index::LLANOWAR_ELVES]
        .map(|card| lk::obj(&e, lk::P1, card));
    e.dev_state_mut(lk::P0)
        .expect("the harness may set up")
        .set_tapped(theirs[0], true);
    e.refresh_offer();
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    (e, theirs)
}

/// "Target creature with power less than the number of cards in your
/// graveyard": with three cards there, power 3 is not less. The Ogre untaps,
/// changes sides with haste, attacks its owner, and goes back at the end of
/// the turn.
#[test]
fn temporary_insanity_borrows_a_creature_weaker_than_the_graveyard_is_deep() {
    let (mut e, [ogre, giant, elves]) = board();
    cast_with_floating(&mut e, lk::P0, temporary_insanity());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is asked, got {:?}", e.pending());
    };
    assert!(options.contains(&ogre) && options.contains(&elves));
    assert!(!options.contains(&giant), "3 is not less than 3");
    lk::aim(&mut e, &[ogre], &[]);
    lk::settle(&mut e);

    let controller = |e: &Engine<RegistryLookup>| e.state().object(ogre).unwrap().controller;
    assert_eq!(controller(&e), lk::P0);
    assert!(!lk::tapped(&e, ogre), "untapped");
    assert!(keywords(&e, ogre).contains(KeywordSet::HASTE));
    let _ = lk::attack(&mut e, &[ogre]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 18);

    lk::next_main(&mut e, lk::P1);
    assert_eq!(controller(&e), lk::P1, "until end of turn");
    assert!(!keywords(&e, ogre).contains(KeywordSet::HASTE));
}

/// Below rules revision 6 the card was a stub.
#[test]
fn temporary_insanity_did_nothing_below_revision_6() {
    let old = baylee_cards::by_index_at(temporary_insanity(), 5).unwrap();
    assert!(old.abilities.is_empty());
    let now = baylee_cards::by_index_at(temporary_insanity(), RULES_REVISION).unwrap();
    assert!(!now.abilities.is_empty());
}
