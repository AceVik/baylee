//! Visions of Dread, played: the opponent picks which of their dead creatures you get.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0b12fee3-1ad1-4dc3-bd19-e9ccce5cb829")
}

/// "Target opponent puts a creature card of their choice from their graveyard onto the battlefield
/// under your control."
#[test]
fn the_opponent_chooses_and_you_control_it() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card()],
        &[gray_ogre(), serra_angel(), lightning_bolt()],
    );
    let ogre = kit::into_graveyard(&mut e, P1, gray_ogre());
    let angel = kit::into_graveyard(&mut e, P1, serra_angel());
    kit::into_graveyard(&mut e, P1, lightning_bolt());
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[], &[P1]);
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!(player, P1, "their choice");
    assert_eq!(offered.len(), 2, "creature cards only");
    assert!(offered.contains(&ogre) && offered.contains(&angel));
    kit::choose(&mut e, &[ogre]);
    kit::settle(&mut e);
    assert_eq!(e.state().object(ogre).unwrap().controller, P0);
    assert_eq!(kit::zone_of(&e, angel), Zone::Graveyard);
}

/// A commander of mana value 5 in the command zone; the spell lies in the graveyard. Returns the
/// table with priority on your main phase and the spell.
fn from_the_graveyard(
    mine: &[CardIndex],
    theirs: &[CardIndex],
) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = Duel::new(SEED, forest())
        .commander(0, &[index::JASMINE_BOREAL])
        .battlefield(0, mine)
        .battlefield(1, theirs)
        .hand(0, &[card()])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let spell = hand_to_graveyard(&mut e, P0, card());
    (e, spell)
}

/// Whether the flashback cast is offered right now.
fn flashback_offered(e: &Engine<RegistryLookup>, spell: ObjectId) -> bool {
    matches!(e.pending(), Pending::Priority { player, legal } if *player == P0 && legal.castable.contains(&spell))
}

/// "Flashback {8}{B}{B}. This spell costs {X} less to cast this way, where X is the greatest
/// mana value of a commander you own on the battlefield or in the command zone."
#[test]
fn flashback_costs_less_by_the_commanders_mana_value() {
    let (mut e, spell) = from_the_graveyard(&[], &[gray_ogre()]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    bury(&mut e, &[ogre]);
    e.refresh_offer();
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    assert!(!flashback_offered(&e, spell), "ten less five is five");
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    assert!(flashback_offered(&e, spell));
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let way = choose_cast_kind(&e, CastModeKind::Flashback);
        e.apply(P0, PlayerAction::ChooseMode(way)).unwrap();
    }
    if !matches!(e.pending(), Pending::Priority { .. }) {
        kit::aim_player(&mut e, P1);
    }
    kit::resolve_with(&mut e, &[ogre]);
    assert_eq!(e.state().object(ogre).unwrap().controller, P0);
    assert_eq!(
        kit::zone_of(&e, spell),
        Zone::Exile,
        "a flashed back card is exiled"
    );
}
