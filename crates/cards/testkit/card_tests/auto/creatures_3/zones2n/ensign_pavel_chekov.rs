//! Ensign Pavel Chekov (TRK), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_core::generated::index;

/// "When Ensign Chekov enters, each opponent exiles the top X cards of their
/// library, where X is the number of differently named lands you control. For
/// each opponent, choose a land card that player owns exiled this way. You may
/// play the chosen cards for as long as they remain exiled."
#[test]
fn chekov_borrows_one_land_of_each_opponent_who_exiled_one() {
    let p2 = PlayerId::new(2);
    for first_has_a_land in [true, false] {
        let under = if first_has_a_land {
            plains()
        } else {
            index::HILL_GIANT
        };
        let mut e = kit::table_now(
            SEED,
            &[
                (
                    &[forest(), forest(), island()],
                    &[index::ENSIGN_PAVEL_CHEKOV],
                ),
                (&[], &[index::GRIZZLY_BEARS, under]),
                (&[], &[]),
            ],
        );
        let under = lk::put_on_top(&mut e, lk::P1, under);
        let bears = lk::put_on_top(&mut e, lk::P1, index::GRIZZLY_BEARS);
        let (first, second) = (lk::top_of(&e, lk::P1, 3), lk::top_of(&e, p2, 3));
        assert_eq!(first[..2], [bears, under]);
        kit::cast_rich(&mut e, lk::P0, index::ENSIGN_PAVEL_CHEKOV);
        if first_has_a_land {
            assert_eq!(kit::answer_offer(&mut e, true), (lk::P0, vec![under]));
        }
        let (asked, lands) = kit::answer_offer(&mut e, true);
        assert_eq!((asked, lands.len()), (lk::P0, 2));
        assert!(second[..2].iter().all(|id| lands.contains(id)));
        lk::settle(&mut e);
        for cards in [&first, &second] {
            assert_eq!(lk::zone_of(&e, cards[0]), Zone::Exile);
            assert_eq!(lk::zone_of(&e, cards[1]), Zone::Exile);
            assert_eq!(lk::zone_of(&e, cards[2]), Zone::Library, "two names");
        }
        let playable = |e: &Engine<RegistryLookup>| {
            [under, bears, lands[0], lands[1]].map(|id| kit::playable(e, lk::P0, id))
        };
        assert_eq!(playable(&e), [first_has_a_land, false, true, false]);

        e.apply(lk::P0, PlayerAction::PlayLand { card: lands[0] })
            .expect("a chosen land");
        assert_eq!(lk::zone_of(&e, lands[0]), Zone::Battlefield);
        lk::next_main(&mut e, lk::P0);
        assert_eq!(playable(&e), [first_has_a_land, false, false, false]);
    }
}
