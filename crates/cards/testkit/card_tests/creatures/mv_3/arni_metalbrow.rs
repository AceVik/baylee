//! Arni Metalbrow: every attacker brings a cheaper friend, and so does the
//! friend.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d799e58a-0032-4df8-a77f-0d824ec15214")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;

const HAND: [CardIndex; 5] = [
    index::CRAW_WURM,
    index::HILL_GIANT,
    index::GRAY_OGRE,
    index::GRIZZLY_BEARS,
    index::LIGHTNING_BOLT,
];

/// "Whenever a creature you control attacks or enters attacking, you may pay
/// {1}{R}. If you do, you may put a creature card with mana value less than
/// that creature's mana value from your hand onto the battlefield tapped and
/// attacking." Hill Giant (4) brings Gray Ogre (3), who brings Grizzly Bears
/// (2), for whom the mana no longer reaches.
#[test]
fn a_giant_brings_an_ogre_who_brings_bears() {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[card(), giant], &[], &HAND, &[]);
    let giant = kit::obj(&e, P0, giant);
    let [ogre, bears] =
        [index::GRAY_OGRE, index::GRIZZLY_BEARS].map(|friend| in_hand(&e, P0, friend).unwrap());
    kit::attackers_offered(&mut e);
    let attackers = vec![(giant, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    let mut offers = vec![];
    wk::drive(
        &mut e,
        |e| stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }),
        |e, pending| match pending {
            Pending::YesNo { .. } => Some(PlayerAction::YesNo(kit::pool_total(e, P0) >= 2)),
            Pending::ChooseCards { options, .. } => {
                let friend = if options.contains(&ogre) { ogre } else { bears };
                let mut options = options.clone();
                options.sort();
                offers.push(options);
                Some(PlayerAction::ChooseObjects {
                    objects: vec![friend],
                })
            }
            _ => None,
        },
    );
    let mut first = vec![ogre, bears];
    first.sort();
    assert_eq!(offers, [first, vec![bears]], "always a smaller one");
    for friend in [ogre, bears] {
        assert_eq!(kit::zone_of(&e, friend), Zone::Battlefield);
        assert!(kit::tapped(&e, friend));
    }
    assert_eq!(kit::pool_total(&e, P0), 0, "paid twice");
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 3 - 2 - 2);
}

/// A creature that enters without attacking brings nobody.
#[test]
fn an_ordinary_entry_is_no_trigger() {
    let mut e = kit::game_now(SEED, &[card()], &[], &HAND, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 8)]);
    kit::cast_at(&mut e, P0, index::HILL_GIANT, &[], &[]);
    pass_until(&mut e, |e| {
        on_battlefield(e, P0, index::HILL_GIANT).is_some()
    });
    assert!(stack_is_empty(&e));
}
