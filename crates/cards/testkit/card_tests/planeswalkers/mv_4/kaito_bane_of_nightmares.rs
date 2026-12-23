//! Kaito, Bane of Nightmares, played: a Ninja on your own turn, a planeswalker on everybody else's.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::types::TypeSet;
use kit::{P0, P1};

const NINJUTSU: u32 = 0;
const EMBLEM: u32 = 4;
const SURVEIL: u32 = 5;
const STUN: u32 = 6;

fn card() -> CardIndex {
    card_index("fa43077b-5d8b-4fb1-8dda-2a9185e6715e")
}

fn loyalty(e: &Engine<RegistryLookup>, id: ObjectId) -> u16 {
    counters_on(e, id, baylee_cards_dsl::CounterKind::Loyalty)
}

fn types(e: &Engine<RegistryLookup>, id: ObjectId) -> TypeSet {
    e.state().object(id).unwrap().characteristics().types
}

/// "Ninjutsu {1}{U}{B}", and then "he's a 3/4 Ninja creature": he enters
/// attacking and hits for three.
#[test]
fn by_ninjutsu_he_attacks_the_turn_he_comes() {
    let mut e = kit::game_now(SEED, &[ornithopter()], &[], &[card()], &[]);
    let thopter = kit::obj(&e, P0, ornithopter());
    kit::attack(&mut e, &[thopter]);
    kit::block(&mut e, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Black, 1)]);
    activate(&mut e, P0, card(), NINJUTSU);
    kit::choose(&mut e, &[thopter]);
    pass_until(&mut e, |e| on_battlefield(e, P0, card()).is_some());
    let kaito = kit::obj(&e, P0, card());
    assert_eq!(loyalty(&e, kaito), 4);
    assert!(kit::tapped(&e, kaito));
    let attacks = e.state().combat.attackers().iter();
    assert!(
        attacks.clone().any(|attack| attack.creature == kaito),
        "attacking: {:?} {:?}",
        types(&e, kaito),
        attacks.collect::<Vec<_>>()
    );
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(kit::zone_of(&e, thopter), Zone::Hand);
}

#[test]
fn he_is_a_creature_on_your_turn_alone_and_only_with_loyalty() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let kaito = kit::obj(&e, P0, card());
    assert_eq!(types(&e, kaito), TypeSet::CREATURE, "no planeswalker now");
    assert_eq!(pt(&e, kaito), (3, 4));
    assert!(keywords(&e, kaito).contains(baylee_cards_dsl::KeywordSet::HEXPROOF));

    kit::next_main(&mut e, P1);
    assert_eq!(types(&e, kaito), TypeSet::PLANESWALKER);
    assert!(!keywords(&e, kaito).contains(baylee_cards_dsl::KeywordSet::HEXPROOF));
}

/// "While he's a creature, damage dealt to him won't cause loyalty counters
/// to be removed. You can still activate Kaito's loyalty abilities."
#[test]
fn damage_on_your_turn_takes_no_loyalty() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[lightning_bolt()]);
    let kaito = kit::obj(&e, P0, card());
    activate(&mut e, P0, card(), EMBLEM);
    kit::settle(&mut e);
    assert_eq!(loyalty(&e, kaito), 5);
    assert_eq!(
        pt(&e, kaito),
        (4, 5),
        "a Ninja he is, and gets his own emblem"
    );
    e.dev_state_mut(P0)
        .unwrap()
        .object_mut(kaito)
        .unwrap()
        .damage = 3;
    kit::next_main(&mut e, P1);
    assert_eq!(loyalty(&e, kaito), 5);
}

/// "Surveil 2. Then draw a card for each opponent who lost life this turn."
#[test]
fn he_draws_for_an_opponent_who_lost_life() {
    for hurt in [false, true] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[lightning_bolt()], &[]);
        if hurt {
            kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
            kit::cast_at(&mut e, P0, lightning_bolt(), &[], &[P1]);
        } else {
            kit::into_graveyard(&mut e, P0, lightning_bolt());
        }
        activate(&mut e, P0, card(), SURVEIL);
        pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
        let Pending::Arrange { cards, .. } = e.pending().clone() else {
            unreachable!()
        };
        let piles = vec![cards, Vec::new()];
        e.apply(P0, PlayerAction::Arrange { piles }).unwrap();
        kit::settle(&mut e);
        assert_eq!(kit::cards_in_hand(&e, P0), usize::from(hurt));
        assert_eq!(loyalty(&e, kit::obj(&e, P0, card())), 4);
    }
}

/// "Tap target creature. Put two stun counters on it": it misses two untaps.
/// Two more loyalty spent, he is a planeswalker with none and gone.
#[test]
fn a_stunned_creature_stays_tapped_for_two_untap_steps() {
    let mut e = kit::game_now(SEED, &[card()], &[gray_ogre()], &[], &[]);
    let (kaito, ogre) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, gray_ogre()));
    activate(&mut e, P0, card(), STUN);
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    let stun = baylee_cards_dsl::CounterKind::Stun;
    assert!(kit::tapped(&e, ogre));
    assert_eq!(counters_on(&e, ogre, stun), 2);
    kit::next_main(&mut e, P1);
    assert!(kit::tapped(&e, ogre));
    assert_eq!(counters_on(&e, ogre, stun), 1);
    kit::next_main(&mut e, P0);
    activate(&mut e, P0, card(), STUN);
    kit::aim(&mut e, &[ogre], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, kaito), Zone::Graveyard);
    assert_eq!(counters_on(&e, ogre, stun), 3);
}
