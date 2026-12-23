//! Heliod, the Radiant Dawn: brings an enchantment back, and turned over makes
//! what your opponents draw your discount.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c27c6ba9-8d72-4101-b3a5-1e8d81755568")
}

/// "When Heliod enters, return target enchantment card that isn't a God from
/// your graveyard to your hand." A second Heliod is a God.
#[test]
fn he_returns_an_enchantment_that_is_no_god() {
    let strength = index::HOLY_STRENGTH;
    let hand = [card(), card(), strength];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let lost = kit::into_graveyard(&mut e, P0, strength);
    kit::into_graveyard(&mut e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        unreachable!()
    };
    assert_eq!(options.as_slice(), [lost]);
    kit::aim(&mut e, &[lost], &[]);
    kit::settle(&mut e);
    assert_eq!(in_hand(&e, P0, strength), Some(lost));
}

/// "You may cast spells as though they had flash. Spells you cast cost {1}
/// less to cast for each card your opponents have drawn this turn." On the
/// other seat's turn, after its draw, the Bears cost {G}.
#[test]
fn turned_over_he_makes_the_bears_an_instant_for_one() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears], &[]);
    let heliod = kit::obj(&e, P0, card());
    let before = kit::life(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(kit::life(&e, P0), before - 2, "Phyrexian mana");
    assert_eq!(e.state().object(heliod).unwrap().face_index, 1);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(!kit::castable(&e, P0, bears), "nobody has drawn");
    kit::to_step(&mut e, P0, Step::End);
    pass_until(&mut e, |e| {
        e.state().turn.active == P1
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == P0)
    });
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, bears, &[], &[]);
    kit::obj(&e, P0, bears);
    assert_eq!(kit::pool_total(&e, P0), 0);
}
