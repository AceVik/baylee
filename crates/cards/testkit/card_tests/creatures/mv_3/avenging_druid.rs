//! `cards/creatures/mv_3/avenging_druid.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_card_testkit::card_tests::partials_w1b_kit as kit;
use baylee_core::preset::RULES_REVISION;

fn avenging_druid() -> CardIndex {
    card_index("1f3fb367-60b5-4b36-9604-3064afdac0d9")
}

/// The Druid hits player 1 with a Gray Ogre, a Lightning Bolt and a Mountain
/// on top of its controller's library, in that order. Stops in the combat
/// damage step, with the trigger (if there is one) still to resolve.
fn hit(revision: u16) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mut e = lk::game_at(
        revision,
        SEED,
        &[avenging_druid()],
        &[],
        &[gray_ogre(), lightning_bolt(), mountain()],
        &[],
    );
    let cards = kit::stack_library(&mut e, lk::P0, &[gray_ogre(), lightning_bolt(), mountain()]);
    let druid = lk::obj(&e, lk::P0, avenging_druid());
    lk::attack(&mut e, &[druid]);
    lk::block(&mut e, &[]);
    (e, cards)
}

/// "Whenever this creature deals damage to an opponent, you may reveal cards
/// from the top of your library until you reveal a land card. If you do, put
/// that card onto the battlefield and put all other cards revealed this way
/// into your graveyard."
#[test]
fn avenging_druid_digs_to_a_land_when_it_deals_damage() {
    let (mut e, cards) = hit(RULES_REVISION);
    let library = library_size(&e, lk::P0);
    assert_eq!(lk::until_asked(&mut e), lk::P0, "you may");
    assert_eq!(lk::life(&e, lk::P1), 19);
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, cards[2]), Zone::Battlefield);
    assert_eq!(e.state().object(cards[2]).unwrap().controller, lk::P0);
    assert_eq!(lk::zone_of(&e, cards[0]), Zone::Graveyard);
    assert_eq!(lk::zone_of(&e, cards[1]), Zone::Graveyard);
    assert_eq!(library_size(&e, lk::P0), library - 3, "and not a card more");
}

/// Declined, nothing is revealed. Below revision 6 nothing was asked.
#[test]
fn avenging_druid_leaves_the_library_alone_when_declined() {
    let (mut e, cards) = hit(RULES_REVISION);
    lk::until_asked(&mut e);
    lk::yes_no(&mut e, false);
    lk::through_combat(&mut e);
    assert!(cards.iter().all(|c| lk::zone_of(&e, *c) == Zone::Library));

    let (mut e, cards) = hit(5);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 19);
    assert!(cards.iter().all(|c| lk::zone_of(&e, *c) == Zone::Library));
}
