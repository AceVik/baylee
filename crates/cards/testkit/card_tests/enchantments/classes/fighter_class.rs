//! Fighter Class, played: an Equipment, cheaper equipping, then a forced block.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8a280ba8-6b7b-46dd-9c2b-6d0027cfff30")
}

#[test]
fn entering_it_finds_an_equipment() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), index::LOXODON_WARHAMMER, ornithopter()],
        &[],
    );
    let thopter = hand_to_library_top(&mut e, P0, ornithopter());
    let hammer = hand_to_library_top(&mut e, P0, index::LOXODON_WARHAMMER);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::White, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[thopter, hammer]);
    assert_eq!(kit::zone_of(&e, hammer), Zone::Hand);
    assert_eq!(
        kit::zone_of(&e, thopter),
        Zone::Library,
        "no Equipment card"
    );
}

#[test]
fn level_two_takes_two_off_an_equip_and_level_three_forces_a_block() {
    let mut e = kit::game_now(
        SEED,
        &[card(), index::LOXODON_WARHAMMER, gray_ogre()],
        &[ornithopter()],
        &[],
        &[],
    );
    let ogre = kit::obj(&e, P0, gray_ogre());
    let thopter = kit::obj(&e, P1, ornithopter());
    let colors = [(ManaColor::Red, 2), (ManaColor::White, 1)];
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    let hammer_equip = |e: &Engine<RegistryLookup>| {
        (0..4).any(|i| kit::offered(e, index::LOXODON_WARHAMMER, P0, i))
    };
    assert!(!hammer_equip(&e), "equip costs three");
    pass_until(&mut e, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    kit::float(&mut e, P0, &colors);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    assert!(hammer_equip(&e), "equip costs one at level 2");
    kit::float(&mut e, P0, &[(ManaColor::Red, 3), (ManaColor::White, 2)]);
    kit::use_ability(&mut e, P0, card(), 3, &[], &[]);

    kit::next_main(&mut e, P0);
    kit::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(ogre, Defender::Player(P1))],
        },
    )
    .unwrap();
    let offered = pass_until_targets(&mut e, P0);
    assert!(offered.contains(&thopter));
    kit::aim(&mut e, &[thopter], &[]);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    assert!(
        e.apply(P1, PlayerAction::DeclareBlockers { blockers: vec![] })
            .is_err(),
        "the Ornithopter is able and has to block"
    );
    kit::block(&mut e, &[(thopter, ogre)]);
}
