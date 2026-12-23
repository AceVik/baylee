//! Insidious Dreams (TOR #66), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "As an additional cost to cast this spell, discard X cards. Search your
/// library for X cards, then shuffle and put those cards on top in any order."
/// The order is the one they are named in, the last one uppermost.
#[test]
fn insidious_dreams_trades_x_cards_for_the_top_of_the_library() {
    for bears_on_top in [false, true] {
        let mut e = lk::game_now(
            SEED,
            &[],
            &[],
            &[
                index::INSIDIOUS_DREAMS,
                sol_ring(),
                gray_ogre(),
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
            ],
            &[],
        );
        let bears = lk::put_on_top(&mut e, lk::P0, index::GRIZZLY_BEARS);
        let giant = lk::put_on_top(&mut e, lk::P0, index::HILL_GIANT);
        let paid = [sol_ring(), gray_ogre()].map(|card| in_hand(&e, lk::P0, card).unwrap());
        lk::float(&mut e, lk::P0, &[(ManaColor::Black, 4)]);
        lk::announce(&mut e, lk::P0, index::INSIDIOUS_DREAMS, 0, 2, &[], &[]);
        for _ in 0..2 {
            if let Pending::ChooseCards { options, max, .. } = e.pending().clone() {
                let next: Vec<_> = paid
                    .into_iter()
                    .filter(|card| options.contains(card))
                    .take(usize::from(max))
                    .collect();
                lk::choose(&mut e, &next);
            }
        }
        for card in paid {
            assert_eq!(lk::zone_of(&e, card), Zone::Graveyard, "a cost");
        }
        let (player, options) = lk::card_choice(&mut e);
        assert_eq!(player, lk::P0);
        assert!(options.contains(&bears) && options.contains(&giant));
        let [upper, lower] = if bears_on_top {
            [bears, giant]
        } else {
            [giant, bears]
        };
        lk::choose(&mut e, &[lower, upper]);
        lk::settle(&mut e);
        assert_eq!(lk::top_of(&e, lk::P0, 2), [upper, lower]);
    }
}
