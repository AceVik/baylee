//! Trickster's Stratagem (MSH), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// "The owner of target creature an opponent controls puts it into their library
/// second from the top or on the bottom. Then up to one target creature you
/// control connives. (Draw a card, then discard a card. If you discarded a
/// nonland card, put a +1/+1 counter on that creature.)"
#[test]
fn the_stratagem_buries_one_creature_and_lets_another_connive() {
    for (second, conniver) in [(true, true), (false, true), (false, false)] {
        let hand = [index::TRICKSTER_S_STRATAGEM, index::SHOCK];
        let mut e = kit::table_now(
            SEED,
            &[
                (&[index::HILL_GIANT], &hand),
                (&[index::GRIZZLY_BEARS], &[]),
            ],
        );
        let giant = lk::obj(&e, lk::P0, index::HILL_GIANT);
        let bears = lk::obj(&e, lk::P1, index::GRIZZLY_BEARS);
        let shock = in_hand(&e, lk::P0, index::SHOCK).expect("in hand");
        let top = lk::top_of(&e, lk::P1, 1)[0];
        kit::cast_rich(&mut e, lk::P0, index::TRICKSTER_S_STRATAGEM);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut e, &[bears], &[]);
        let mine: &[ObjectId] = if conniver { &[giant] } else { &[] };
        lk::aim(&mut e, mine, &[]);
        assert_eq!(kit::answer_offer(&mut e, second), (lk::P1, vec![]));
        if conniver {
            let (asked, held) = lk::card_choice(&mut e);
            assert_eq!((asked, held.len()), (lk::P0, 2), "a card was drawn");
            lk::choose(&mut e, &[shock]);
        }
        lk::settle(&mut e);
        if second {
            assert_eq!(lk::top_of(&e, lk::P1, 2), [top, bears]);
        } else {
            assert_eq!(kit::library(&e, lk::P1)[0], bears);
        }
        let grown = i16::from(conniver);
        assert_eq!(pt(&e, giant), (3 + grown, 3 + grown));
        assert_eq!(lk::cards_in_hand(&e, lk::P0), 1);
    }
}
