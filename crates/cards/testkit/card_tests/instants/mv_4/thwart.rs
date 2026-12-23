//! `cards/instants/mv_4/thwart.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::island_cost_kit::{cast_returning_islands, may_cast};
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;

fn thwart() -> CardIndex {
    card_index("615a149a-2869-4b18-bbbe-9ec1825049d7")
}

/// Player 0 casts a Gray Ogre and passes; player 1 holds Thwart over
/// `islands` Islands.
fn facing_an_ogre(revision: u16, islands: usize) -> (Engine<RegistryLookup>, ObjectId) {
    let board = vec![island(); islands];
    let mut e = lk::game_at(revision, SEED, &[], &board, &[gray_ogre()], &[thwart()]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, lk::P0, gray_ogre());
    let ogre = on_stack(&e, gray_ogre()).expect("the Ogre is a spell");
    lk::pass_once(&mut e);
    (e, ogre)
}

/// "You may return three Islands you control to their owner's hand rather than
/// pay this spell's mana cost. Counter target spell." Three Islands do, two do
/// not. Below revision 6 only the mana did.
#[test]
fn thwart_counters_a_spell_for_three_islands() {
    let (mut e, ogre) = facing_an_ogre(RULES_REVISION, 3);
    cast_returning_islands(&mut e, lk::P1, thwart(), 3, Some(ogre));
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, ogre), Zone::Graveyard);

    let (e, _) = facing_an_ogre(RULES_REVISION, 2);
    assert!(!may_cast(&e, lk::P1, thwart()));
    let (e, _) = facing_an_ogre(5, 3);
    assert!(!may_cast(&e, lk::P1, thwart()), "three mana, not four");
}

/// The printed {2}{U}{U} still pays for it.
#[test]
fn thwart_can_be_cast_for_its_mana_cost() {
    let (mut e, ogre) = facing_an_ogre(RULES_REVISION, 0);
    lk::float(&mut e, lk::P1, &[(ManaColor::Blue, 4)]);
    lk::cast_at(&mut e, lk::P1, thwart(), &[ogre], &[]);
    assert_eq!(lk::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(lk::pool_total(&e, lk::P1), 0);
}
