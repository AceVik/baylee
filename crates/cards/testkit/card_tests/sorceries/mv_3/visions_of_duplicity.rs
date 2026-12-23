//! Visions of Duplicity, played: two opponents swap creatures, yours stay out of it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ba85f0b0-b08c-4e62-a56e-b3ab7d699175")
}

/// "Exchange control of two target creatures you don't control": two opponents trade theirs.
#[test]
fn two_opponents_trade_their_creatures() {
    let p2 = PlayerId::new(2);
    let mut e = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[serra_angel()])
        .battlefield(1, &[gray_ogre()])
        .battlefield(2, &[ornithopter()])
        .hand(0, &[card()])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut e);
    reach_main_phase(&mut e, P0);
    let ogre = kit::obj(&e, P1, gray_ogre());
    let thopter = kit::obj(&e, p2, ornithopter());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a first target, got {:?}", e.pending())
    };
    assert_eq!(options.len(), 2, "your Angel is no target");
    kit::aim(&mut e, &[ogre], &[]);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a second target, got {:?}", e.pending())
    };
    assert_eq!(options, vec![thopter], "two targets, not one twice");
    kit::aim(&mut e, &[thopter], &[]);
    kit::settle(&mut e);
    assert_eq!(e.state().object(ogre).unwrap().controller, p2);
    assert_eq!(e.state().object(thopter).unwrap().controller, P1);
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

/// "Flashback {8}{U}{U}. This spell costs {X} less to cast this way, where X is the greatest
/// mana value of a commander you own on the battlefield or in the command zone."
#[test]
fn flashback_costs_less_by_the_commanders_mana_value() {
    let (mut e, spell) = from_the_graveyard(&[], &[gray_ogre(), ornithopter()]);
    let ogre = kit::obj(&e, P1, gray_ogre());
    let thopter = kit::obj(&e, P1, ornithopter());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    assert!(!flashback_offered(&e, spell), "ten less five is five");
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    assert!(flashback_offered(&e, spell));
    e.apply(P0, PlayerAction::CastSpell { card: spell })
        .unwrap();
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let way = choose_cast_kind(&e, CastModeKind::Flashback);
        e.apply(P0, PlayerAction::ChooseMode(way)).unwrap();
    }
    kit::aim(&mut e, &[ogre], &[]);
    kit::aim(&mut e, &[thopter], &[]);
    kit::settle(&mut e);
    assert_eq!(
        e.state().object(ogre).unwrap().controller,
        P1,
        "one controller: nothing changes"
    );
    assert_eq!(
        kit::zone_of(&e, spell),
        Zone::Exile,
        "a flashed back card is exiled"
    );
}
