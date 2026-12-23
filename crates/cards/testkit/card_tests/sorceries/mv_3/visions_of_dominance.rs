//! Visions of Dominance, played: one counter, then twice as many, cheaper again beside a commander.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("14290772-ca17-4a55-86b2-7a638929b12d")
}

#[test]
fn the_new_counter_is_doubled_with_the_old_ones() {
    let mut e = kit::game_now(SEED, &[gray_ogre()], &[], &[card()], &[]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::set_counters(&mut e, ogre, baylee_cards_dsl::CounterKind::P1P1, 2);
    kit::float(&mut e, P0, &[(ManaColor::Green, 3)]);
    kit::cast_at(&mut e, P0, card(), &[ogre], &[]);
    assert_eq!(
        counters_on(&e, ogre, baylee_cards_dsl::CounterKind::P1P1),
        6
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

/// "Flashback {8}{G}{G}. This spell costs {X} less to cast this way, where X is the greatest
/// mana value of a commander you own on the battlefield or in the command zone."
#[test]
fn flashback_costs_less_by_the_commanders_mana_value() {
    let (mut e, spell) = from_the_graveyard(&[], &[gray_ogre()]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    assert!(!flashback_offered(&e, spell), "ten less five is five");
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(flashback_offered(&e, spell));
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let way = choose_cast_kind(&e, CastModeKind::Flashback);
        e.apply(P0, PlayerAction::ChooseMode(way)).unwrap();
    }
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, ogre), (4, 4), "any creature may be the target");
    assert_eq!(
        kit::zone_of(&e, spell),
        Zone::Exile,
        "a flashed back card is exiled"
    );
}
