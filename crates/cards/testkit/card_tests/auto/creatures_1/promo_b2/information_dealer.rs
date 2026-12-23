//! Information Dealer (ONS #88), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "{T}: Look at the top X cards of your library, where X is the number of
/// Wizards on the battlefield, then put them back in any order." Alone it
/// shows one card; with the opponent's Wizard two, which change places.
#[test]
fn information_dealer_looks_at_a_card_for_each_wizard() {
    for others in [0, 1] {
        let board = [index::FUGITIVE_WIZARD];
        let mut e = lk::game_now(
            SEED,
            &[index::INFORMATION_DEALER],
            &board[..others],
            &[index::GRIZZLY_BEARS, gray_ogre()],
            &[],
        );
        let ogre = lk::put_on_top(&mut e, lk::P0, gray_ogre());
        let bears = lk::put_on_top(&mut e, lk::P0, index::GRIZZLY_BEARS);
        activate(&mut e, lk::P0, index::INFORMATION_DEALER, 0);
        let after = if others == 0 {
            assert_eq!(lk::card_choice(&mut e), (lk::P0, vec![bears]));
            lk::choose(&mut e, &[]);
            [bears, ogre]
        } else {
            assert_eq!(lk::arrange(&mut e, &[ogre, bears]), lk::P0);
            [ogre, bears]
        };
        lk::settle(&mut e);
        assert_eq!(lk::top_of(&e, lk::P0, 2), after);
    }
}

/// Below rules revision 6 the card was a stub.
#[test]
fn information_dealer_had_no_ability_below_revision_6() {
    assert!(lk::offers_no_ability_at(5, index::INFORMATION_DEALER));
}
