//! Tiger-Tribe Hunter, played: with six power attacking, a sacrifice throws its power at a creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d5b4e9fd-3df6-4d1d-8135-d7c8615b05a7")
}

#[test]
fn with_six_power_a_sacrificed_creature_deals_its_power() {
    let mut e = kit::game_now(SEED, &[card(), gray_ogre()], &[index::HILL_GIANT], &[], &[]);
    let hunter = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P0, gray_ogre());
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(hunter, Defender::Player(P1)), (ogre, Defender::Player(P1))],
        },
    )
    .unwrap();
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!((player, offered), (P0, vec![ogre]), "another creature");
    kit::choose(&mut e, &[ogre]);
    let targets = pass_until_targets(&mut e, P0);
    assert!(targets.contains(&giant));
    kit::aim(&mut e, &[giant], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, giant), 2);
}

#[test]
fn alone_it_has_too_little_power() {
    let mut e = kit::game_now(SEED, &[card(), gray_ogre()], &[index::HILL_GIANT], &[], &[]);
    let hunter = kit::obj(&e, P0, card());
    kit::attack(&mut e, &[hunter]);
    assert!(stack_is_empty(&e));
    assert!(on_battlefield(&e, P0, gray_ogre()).is_some());
}
