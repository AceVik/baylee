//! "You may cast this spell as though it had flash. If you cast it any time a
//! sorcery couldn't have been cast, the controller of the permanent it becomes
//! sacrifices it at the beginning of the next cleanup step."
//!
//! Each card is cast in its caster's own main phase, where it stays, and in the
//! opponent's turn, where it goes at the cleanup step. Below rules revision 6
//! the sentence was missing and the cards were cast like sorceries.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use lk::{P0, P1};

type Game = Engine<RegistryLookup>;

/// Casts `card` on `host` for player 0, if it is offered. An Aura that asks for
/// a colour hears white.
#[track_caller]
fn cast(
    e: &mut Game,
    card: CardIndex,
    mana: &[(ManaColor, u32)],
    host: ObjectId,
) -> Option<ObjectId> {
    lk::float(e, P0, mana);
    if !lk::castable(e, P0, card) {
        return None;
    }
    let id = in_hand(e, P0, card).unwrap();
    cast_with_floating(e, P0, card);
    if matches!(e.pending(), Pending::ChooseTargets { .. }) {
        lk::aim(e, &[host], &[]);
    }
    pass_until(e, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::ChooseColor { .. })
    });
    if let Pending::ChooseColor { player, .. } = *e.pending() {
        e.apply(player, PlayerAction::ChooseColor(ManaColor::White))
            .unwrap();
        lk::settle(e);
    }
    Some(id)
}

/// Plays `card` on player 0's `host` in both turns and at both sides of the
/// revision; `on` says whether the host has what the card gives.
#[track_caller]
fn plays(
    card: CardIndex,
    mana: &[(ManaColor, u32)],
    host: CardIndex,
    on: impl Fn(&Game, ObjectId) -> bool,
) {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[host], &[], &[card], &[]);
        let body = lk::obj(&e, P0, host);
        assert!(!on(&e, body));
        let played = cast(&mut e, card, mana, body).expect("a sorcery could be cast");
        assert!(on(&e, body), "revision {revision}");
        lk::next_main(&mut e, P0);
        assert_eq!(lk::zone_of(&e, played), Zone::Battlefield, "it stays");
        assert!(on(&e, body));

        let mut e = lk::game_at(revision, SEED, &[host], &[], &[card], &[]);
        let body = lk::obj(&e, P0, host);
        reach_their_main_phase(&mut e, P1);
        lk::pass_once(&mut e);
        let played = cast(&mut e, card, mana, body);
        assert_eq!(played.is_some(), revision > 5, "revision {revision}");
        let Some(played) = played else { continue };
        assert!(on(&e, body));
        lk::next_main(&mut e, P0);
        assert_eq!(lk::zone_of(&e, played), Zone::Graveyard, "sacrificed");
        assert!(!on(&e, body));
    }
}

fn has(e: &Game, id: ObjectId, keyword: KeywordSet) -> bool {
    let object = e.state().object(id).unwrap();
    object.characteristics().keywords.contains(keyword)
}

/// Armor of Thorns (MIR #203): "Enchanted creature gets +2/+2", and it enchants
/// a nonblack creature only.
#[test]
fn armor_of_thorns() {
    let mana = [(ManaColor::Green, 2)];
    plays(index::ARMOR_OF_THORNS, &mana, gray_ogre(), |e, ogre| {
        pt(e, ogre) == (4, 4)
    });
    let board = [gray_ogre(), index::SCATHE_ZOMBIES];
    let mut e = lk::game_now(SEED, &board, &[], &[index::ARMOR_OF_THORNS], &[]);
    lk::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, index::ARMOR_OF_THORNS);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a creature to enchant, got {:?}", e.pending());
    };
    assert_eq!(*options, [lk::obj(&e, P0, gray_ogre())]);
}

/// Grave Servitude (MIR #125): "Enchanted creature gets +3/-1 and is black."
#[test]
fn grave_servitude() {
    use baylee_core::color::{Color, ColorSet};
    let mana = [(ManaColor::Black, 2)];
    plays(index::GRAVE_SERVITUDE, &mana, gray_ogre(), |e, ogre| {
        let colors = e.state().object(ogre).unwrap().characteristics().colors;
        pt(e, ogre) == (5, 1) && colors == ColorSet::from_slice(&[Color::Black])
    });
}

/// Lightning Reflexes (MIR #186): "Enchanted creature gets +1/+0 and has first
/// strike."
#[test]
fn lightning_reflexes() {
    let mana = [(ManaColor::Red, 2)];
    plays(index::LIGHTNING_REFLEXES, &mana, gray_ogre(), |e, ogre| {
        pt(e, ogre) == (3, 2) && has(e, ogre, KeywordSet::FIRST_STRIKE)
    });
}

/// Mystic Veil (MIR #82): "Enchanted creature has shroud."
#[test]
fn mystic_veil() {
    let mana = [(ManaColor::Blue, 2)];
    plays(index::MYSTIC_VEIL, &mana, gray_ogre(), |e, ogre| {
        has(e, ogre, KeywordSet::SHROUD)
    });
}

/// Parapet (VIS #15): "Creatures you control get +0/+1."
#[test]
fn parapet() {
    let mana = [(ManaColor::White, 2)];
    plays(index::PARAPET, &mana, gray_ogre(), |e, ogre| {
        pt(e, ogre) == (2, 3)
    });
}

/// Relic Ward (VIS #16): "Enchanted artifact has shroud."
#[test]
fn relic_ward() {
    let mana = [(ManaColor::White, 2)];
    plays(index::RELIC_WARD, &mana, index::ROD_OF_RUIN, |e, rod| {
        has(e, rod, KeywordSet::SHROUD)
    });
}

/// Soar (MIR #93): "Enchanted creature gets +0/+1 and has flying."
#[test]
fn soar() {
    let mana = [(ManaColor::Blue, 2)];
    plays(index::SOAR, &mana, gray_ogre(), |e, ogre| {
        pt(e, ogre) == (2, 3) && has(e, ogre, KeywordSet::FLYING)
    });
}

/// Spider Climb (VIS #121): "Enchanted creature gets +0/+3 and has reach."
#[test]
fn spider_climb() {
    let mana = [(ManaColor::Green, 1)];
    plays(index::SPIDER_CLIMB, &mana, gray_ogre(), |e, ogre| {
        pt(e, ogre) == (2, 5) && has(e, ogre, KeywordSet::REACH)
    });
}

/// Ward of Lights (MIR #49): "Enchanted creature has protection from the chosen
/// color. This effect doesn't remove this Aura." White is chosen: the white
/// Aura stays on, and a white spell no longer finds the creature.
#[test]
fn ward_of_lights() {
    let mana = [(ManaColor::White, 2)];
    let ward = index::WARD_OF_LIGHTS;
    plays(ward, &mana, gray_ogre(), |e, ogre| {
        on_battlefield(e, P0, ward)
            .is_some_and(|ward| e.state().object(ward).unwrap().attached_to == Some(ogre))
    });
    let theirs = [index::GRIZZLY_BEARS];
    let swords = [index::SWORDS_TO_PLOWSHARES];
    let mut e = lk::game_now(SEED, &[gray_ogre()], &theirs, &[ward], &swords);
    let ogre = lk::obj(&e, P0, gray_ogre());
    cast(&mut e, ward, &mana, ogre).expect("castable");
    lk::pass_once(&mut e);
    lk::float(&mut e, P1, &[(ManaColor::White, 1)]);
    cast_with_floating(&mut e, P1, index::SWORDS_TO_PLOWSHARES);
    let Pending::ChooseTargets { options, .. } = e.pending() else {
        panic!("a creature to exile, got {:?}", e.pending());
    };
    assert_eq!(*options, [lk::obj(&e, P1, index::GRIZZLY_BEARS)]);
}
