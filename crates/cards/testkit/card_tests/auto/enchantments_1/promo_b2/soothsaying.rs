//! Soothsaying (MMQ #104), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "{X}: Look at the top X cards of your library, then put them back in any
/// order": one card is shown and stays, two are put back turned round.
#[test]
fn soothsaying_looks_at_x_cards_and_orders_them() {
    let mut e = lk::game_now(
        SEED,
        &[index::SOOTHSAYING],
        &[],
        &[index::GRIZZLY_BEARS, gray_ogre()],
        &[],
    );
    let ogre = lk::put_on_top(&mut e, lk::P0, gray_ogre());
    let bears = lk::put_on_top(&mut e, lk::P0, index::GRIZZLY_BEARS);
    let look = |e: &mut Engine<RegistryLookup>, x: u32| {
        lk::float(e, lk::P0, &[(ManaColor::Colorless, x)]);
        activate(e, lk::P0, index::SOOTHSAYING, 1);
        if matches!(e.pending(), Pending::ChooseNumber { .. }) {
            e.apply(lk::P0, PlayerAction::ChooseNumber(x)).unwrap();
        }
    };
    look(&mut e, 1);
    assert_eq!(lk::card_choice(&mut e), (lk::P0, vec![bears]), "it is seen");
    lk::choose(&mut e, &[]);
    lk::settle(&mut e);
    assert_eq!(lk::top_of(&e, lk::P0, 2), [bears, ogre]);

    look(&mut e, 2);
    assert_eq!(lk::arrange(&mut e, &[ogre, bears]), lk::P0);
    lk::settle(&mut e);
    assert_eq!(lk::top_of(&e, lk::P0, 2), [ogre, bears]);
}

/// "{3}{U}{U}: Shuffle your library."
#[test]
fn soothsaying_shuffles_the_library() {
    let mut e = lk::game_now(SEED, &[index::SOOTHSAYING], &[], &[], &[]);
    let before = lk::top_of(&e, lk::P0, 40);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 5)]);
    lk::use_ability(&mut e, lk::P0, index::SOOTHSAYING, 0, &[], &[]);
    let after = lk::top_of(&e, lk::P0, 40);
    assert_eq!(before.len(), after.len());
    assert_ne!(before, after);
}

/// Below rules revision 6 the card was a stub.
#[test]
fn soothsaying_had_no_ability_below_revision_6() {
    assert!(lk::offers_no_ability_at(5, index::SOOTHSAYING));
}
