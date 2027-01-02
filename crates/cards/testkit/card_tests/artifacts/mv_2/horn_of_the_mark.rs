//! `horn_of_the_mark.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever two or more creatures you control attack a player": one attacker
/// is not enough.
#[test]
fn two_attackers_find_a_third() {
    let horn = card_index("9b836c32-84f0-41ae-b7d9-67b92c743c60");
    let (bears, giant, wurm) = (index::GRIZZLY_BEARS, index::HILL_GIANT, index::CRAW_WURM);
    for number in [1, 2] {
        let mut e = lk::game_now(SEED, &[horn, bears, giant], &[], &[wurm], &[]);
        let on_top = lk::put_on_top(&mut e, P0, wurm);
        let both = [lk::obj(&e, P0, bears), lk::obj(&e, P0, giant)];
        let offer = lk::attackers_offered(&mut e);
        assert!(both.iter().all(|id| offer.contains(id)));
        e.apply(
            P0,
            PlayerAction::DeclareAttackers {
                attackers: both[..number]
                    .iter()
                    .map(|id| (*id, Defender::Player(P1)))
                    .collect(),
            },
        )
        .expect("both are offered");
        lk::go_on(&mut e);
        if number == 2 {
            let (player, offer) = lk::card_choice(&mut e);
            assert_eq!((player, offer), (P0, vec![on_top]));
            lk::choose(&mut e, &[on_top]);
            lk::settle(&mut e);
        }
        let zone = if number == 2 {
            Zone::Hand
        } else {
            Zone::Library
        };
        assert_eq!(lk::zone_of(&e, on_top), zone);
    }
}
