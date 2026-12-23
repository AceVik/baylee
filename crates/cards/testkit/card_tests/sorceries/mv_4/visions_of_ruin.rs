//! Visions of Ruin, played: each opponent gives up an artifact and you get a Treasure for it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3570001c-844f-4319-9850-ab997d62a83b")
}

#[test]
fn a_treasure_for_each_artifact_given_up() {
    let mut e = kit::game_now(
        SEED,
        &[ornithopter()],
        &[ornithopter(), index::MIND_STONE],
        &[card()],
        &[],
    );
    let stone = kit::obj(&e, P1, index::MIND_STONE);
    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[], &[]);
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!(
        (player, offered.len()),
        (P1, 2),
        "their choice of an artifact"
    );
    kit::choose(&mut e, &[stone]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, stone), Zone::Graveyard);
    assert_eq!(tokens_of(&e, P0).len(), 1);
    assert!(
        on_battlefield(&e, P0, ornithopter()).is_some(),
        "yours stays"
    );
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

/// "Flashback {8}{R}{R}. This spell costs {X} less to cast this way, where X is the greatest
/// mana value of a commander you own on the battlefield or in the command zone."
#[test]
fn flashback_costs_less_by_the_commanders_mana_value() {
    let (mut e, spell) = from_the_graveyard(&[], &[]);

    kit::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    assert!(!flashback_offered(&e, spell), "ten less five is five");
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    assert!(flashback_offered(&e, spell));
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let way = choose_cast_kind(&e, CastModeKind::Flashback);
        e.apply(P0, PlayerAction::ChooseMode(way)).unwrap();
    }
    kit::settle(&mut e);
    assert!(
        tokens_of(&e, P0).is_empty(),
        "nothing sacrificed, no Treasure"
    );
    assert_eq!(
        kit::zone_of(&e, spell),
        Zone::Exile,
        "a flashed back card is exiled"
    );
}
