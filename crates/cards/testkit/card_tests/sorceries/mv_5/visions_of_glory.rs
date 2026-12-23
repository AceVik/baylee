//! Visions of Glory, played: a Human for each creature you control, cheaper again beside a commander.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("ef47c447-bd7f-43c6-b4db-4a848c39820c")
}

#[test]
fn each_creature_you_control_brings_a_human() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre(), ornithopter()],
        &[gray_ogre()],
        &[card()],
        &[],
    );
    kit::float(&mut e, P0, &[(ManaColor::White, 5)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let humans = tokens_of(&e, P0);
    assert_eq!(humans.len(), 2, "theirs is not counted");
    assert_eq!(pt(&e, humans[0]), (1, 1));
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

/// "Flashback {8}{W}{W}. This spell costs {X} less to cast this way, where X is the greatest
/// mana value of a commander you own on the battlefield or in the command zone."
#[test]
fn flashback_costs_less_by_the_commanders_mana_value() {
    let (mut e, spell) = from_the_graveyard(&[gray_ogre()], &[]);

    kit::float(&mut e, P0, &[(ManaColor::White, 4)]);
    assert!(!flashback_offered(&e, spell), "ten less five is five");
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    assert!(flashback_offered(&e, spell));
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let way = choose_cast_kind(&e, CastModeKind::Flashback);
        e.apply(P0, PlayerAction::ChooseMode(way)).unwrap();
    }
    kit::settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 1);
    assert_eq!(
        kit::zone_of(&e, spell),
        Zone::Exile,
        "a flashed back card is exiled"
    );
}
