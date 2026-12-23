//! Qasali Ambusher: while you are attacked, a Forest and a Plains are all it
//! needs.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("cbd106fb-c9c5-4c5e-8801-619b7c8ff5a6")
}

/// Player 1 attacks player 0 with a Gray Ogre; is the Ambusher castable then?
fn castable_under_attack(lands: &[CardIndex]) -> (Engine<RegistryLookup>, bool) {
    let ogre = index::GRAY_OGRE;
    let mut e = kit::game_now(SEED, lands, &[ogre], &[card()], &[]);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    let attackers = vec![(kit::obj(&e, P1, ogre), Defender::Player(P0))];
    e.apply(P1, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == P0),
    );
    let castable = kit::castable(&e, P0, card());
    (e, castable)
}

/// Answers how to cast it where that is asked: there is one way.
#[track_caller]
fn the_only_way(e: &mut Engine<RegistryLookup>) {
    if let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    {
        assert_eq!(options.len(), 1, "{options:?}");
        let way = usize::try_from(options[0].index).unwrap();
        e.apply(player, PlayerAction::ChooseMode(way)).unwrap();
    }
}

/// "If a creature is attacking you and you control a Forest and a Plains, you
/// may cast this creature without paying its mana cost and as though it had
/// flash."
#[test]
fn it_ambushes_the_attacker_for_nothing() {
    let (forest, plains) = (index::FOREST, index::PLAINS);
    assert!(
        !castable_under_attack(&[forest, forest]).1,
        "a Plains is missing"
    );
    assert!(!castable_under_attack(&[plains]).1, "a Forest is missing");
    let (mut e, castable) = castable_under_attack(&[forest, plains]);
    assert!(castable);
    cast_with_floating(&mut e, P0, card());
    the_only_way(&mut e);
    kit::settle(&mut e);
    assert!(on_battlefield(&e, P0, card()).is_some());
    let untapped = |land| !kit::tapped(&e, kit::obj(&e, P0, land));
    assert!(untapped(forest) && untapped(plains), "nothing was paid");
}

/// Nobody attacks: it is an ordinary creature spell.
#[test]
fn without_an_attacker_it_costs_its_mana() {
    let lands = [index::FOREST, index::PLAINS];
    let e = kit::game_now(SEED, &lands, &[], &[card()], &[]);
    assert!(!kit::castable(&e, P0, card()));
}
