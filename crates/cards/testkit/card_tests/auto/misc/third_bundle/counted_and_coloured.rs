//! Creatures whose size or colour is set by what is around them, and three
//! cards that stand alone. Below rules revision 6 they were stubs.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::index;
use lk::{P0, P1};

/// Ancient Ooze (SCG #115): "Ancient Ooze's power and toughness are each equal
/// to the total mana value of other creatures you control."
#[test]
fn ancient_ooze_weighs_the_other_creatures() {
    let board = [index::ANCIENT_OOZE, gray_ogre(), index::GRIZZLY_BEARS];
    let mut e = lk::game_now(SEED, &board, &[index::HILL_GIANT], &[], &[]);
    let ooze = lk::obj(&e, P0, index::ANCIENT_OOZE);
    assert_eq!(pt(&e, ooze), (5, 5), "three and two, theirs not counted");
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    kill(&mut e, bears);
    assert_eq!(pt(&e, ooze), (3, 3));
}

/// Soulless One (ONS #171): "Soulless One's power and toughness are each equal
/// to the number of Zombies on the battlefield plus the number of Zombie cards
/// in all graveyards." It is one itself.
#[test]
fn soulless_one_counts_zombies_everywhere() {
    let zombies = index::SCATHE_ZOMBIES;
    let mut e = lk::game_now(SEED, &[index::SOULLESS_ONE], &[zombies], &[], &[zombies]);
    let one = lk::obj(&e, P0, index::SOULLESS_ONE);
    assert_eq!(pt(&e, one), (2, 2));
    lk::into_graveyard(&mut e, P1, zombies);
    let theirs = lk::obj(&e, P1, zombies);
    kill(&mut e, theirs);
    assert_eq!(pt(&e, one), (3, 3), "itself and two cards");
}

/// Alloy Golem (INV #297): "As this creature enters, choose a color. This
/// creature is the chosen color. (It's still an artifact.)"
#[test]
fn alloy_golem_takes_the_chosen_colour() {
    let card = index::ALLOY_GOLEM;
    let mut e = lk::game_now(SEED, &[], &[], &[card], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Colorless, 6)]);
    cast_with_floating(&mut e, P0, card);
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    e.apply(P0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    lk::settle(&mut e);
    let golem = e.state().object(lk::obj(&e, P0, card)).unwrap();
    let now = golem.characteristics();
    assert_eq!(now.colors, ColorSet::from_slice(&[Color::Red]));
    assert!(now.types.contains(TypeSet::ARTIFACT));
}

/// Upwelling (SCG #131): "Players don't lose unspent mana as steps and phases
/// end."
#[test]
fn upwelling_keeps_the_mana_into_the_next_turn() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[index::UPWELLING], &[], &[], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
        reach_their_main_phase(&mut e, P1);
        let kept = if revision > 5 { 3 } else { 0 };
        assert_eq!(lk::pool_total(&e, P0), kept, "revision {revision}");
    }
}

/// Volcanic Wind (MMQ #221): "Volcanic Wind deals X damage divided as you choose
/// among any number of target creatures, where X is the number of creatures on
/// the battlefield as you cast this spell."
#[test]
fn volcanic_wind_divides_one_damage_for_each_creature() {
    let card = index::VOLCANIC_WIND;
    let theirs = [gray_ogre(), index::GRIZZLY_BEARS];
    let mut e = lk::game_now(SEED, &[index::HILL_GIANT], &theirs, &[card], &[]);
    let [ogre, bears] = [gray_ogre(), index::GRIZZLY_BEARS].map(|card| lk::obj(&e, P1, card));
    lk::float(&mut e, P0, &[(ManaColor::Red, 6)]);
    cast_with_floating(&mut e, P0, card);
    lk::aim(&mut e, &[ogre, bears], &[]);
    let Pending::ChooseNumber { min, max, .. } = *e.pending() else {
        panic!("how much for the first, got {:?}", e.pending());
    };
    assert_eq!((min, max), (1, 2), "three in all, one at least for each");
    e.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(lk::damage_on(&e, bears), 1);
}

/// Timeless Witness (MH2 #173): "When this creature enters, return target card
/// from your graveyard to your hand. Eternalize {5}{G}{G}". The token returns a
/// card as well, and is a 4/4 black Zombie Human Shaman.
#[test]
fn timeless_witness_returns_a_card_twice() {
    use baylee_core::generated::subtypes::creature;
    let card = index::TIMELESS_WITNESS;
    let [bolt, bears] = [index::LIGHTNING_BOLT, index::GRIZZLY_BEARS];
    let mut e = lk::game_now(SEED, &[], &[], &[card, bolt, bears], &[]);
    let [bolt, bears] = [bolt, bears].map(|card| lk::into_graveyard(&mut e, P0, card));
    lk::float(&mut e, P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, P0, card);
    lk::resolve_with(&mut e, &[bolt]);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Hand);
    let witness = lk::obj(&e, P0, card);
    assert_eq!(pt(&e, witness), (2, 1));

    kill(&mut e, witness);
    lk::through_combat(&mut e);
    lk::float(&mut e, P0, &[(ManaColor::Green, 7)]);
    let Pending::Priority { legal, .. } = e.pending().clone() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    let mut offers = legal.abilities.iter();
    let (source, ability_index) = *offers
        .find(|(id, _)| *id == witness)
        .expect("eternalize is offered");
    let eternalize = PlayerAction::ActivateAbility {
        source,
        ability_index,
    };
    e.apply(P0, eternalize).unwrap();
    assert_eq!(lk::zone_of(&e, witness), Zone::Exile, "part of the cost");
    lk::resolve_with(&mut e, &[bears]);
    assert_eq!(lk::zone_of(&e, bears), Zone::Hand);
    let battlefield = e.state().zones.list(ZoneLocation::Battlefield);
    let [token] = battlefield[..] else {
        panic!("the token alone, got {battlefield:?}");
    };
    assert_eq!(pt(&e, token), (4, 4));
    let now = e.state().object(token).unwrap().characteristics();
    assert_eq!(now.colors, ColorSet::from_slice(&[Color::Black]));
    for subtype in [creature::ZOMBIE, creature::HUMAN, creature::SHAMAN] {
        assert!(now.subtypes.contains(subtype));
    }
}
