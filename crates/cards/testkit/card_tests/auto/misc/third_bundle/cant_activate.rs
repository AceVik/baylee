//! Permanents that keep abilities from being activated, spells from being cast
//! and creatures from attacking.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::ids::Defender;
use lk::{P0, P1};

type Game = Engine<RegistryLookup>;

/// Whether any ability of `id` is offered to the player holding priority.
fn offers(e: &Game, id: ObjectId) -> bool {
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending());
    };
    legal.mana_abilities.contains(&id) || legal.abilities.iter().any(|(source, _)| *source == id)
}

/// City of Solitude (VIS #102): "Players can cast spells and activate abilities
/// only during their own turns." Below rules revision 6 it was a stub.
#[test]
fn city_of_solitude_leaves_each_turn_to_its_player() {
    let bolt = index::LIGHTNING_BOLT;
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let city = [index::CITY_OF_SOLITUDE];
        let mut e = lk::game_at(
            revision,
            SEED,
            &city,
            &[index::PRODIGAL_SORCERER],
            &[],
            &[bolt],
        );
        let sorcerer = lk::obj(&e, P1, index::PRODIGAL_SORCERER);
        let may_act = |e: &mut Game| {
            lk::float(e, P1, &[(ManaColor::Red, 1)]);
            (lk::castable(e, P1, bolt), offers(e, sorcerer))
        };
        lk::pass_once(&mut e);
        let free = revision == 5;
        assert_eq!(may_act(&mut e), (free, free), "revision {revision}");
        pass_until(&mut e, |e| lk::in_own_main(e, P1));
        assert_eq!(may_act(&mut e), (true, true));
    }
}

/// Stabilizer (SCG #138): "Players can't cycle cards." Below rules revision 6 it
/// was a stub.
#[test]
fn stabilizer_stops_cycling() {
    let disciple = index::DISCIPLE_OF_LAW;
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[index::STABILIZER], &[], &[disciple], &[]);
        lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
        let card = in_hand(&e, P0, disciple).unwrap();
        assert_eq!(offers(&e, card), revision == 5, "revision {revision}");
        assert!(lk::castable(&e, P0, disciple), "it may be cast");
    }
}

/// Katabatic Winds (VIS #110): "Phasing. Creatures with flying can't attack or
/// block, and their activated abilities with {T} in their costs can't be
/// activated." On the battlefield from the start it is phased out in the first
/// turn and back in the next own one.
#[test]
fn katabatic_winds_grounds_the_birds_every_other_turn() {
    let board = [
        index::KATABATIC_WINDS,
        index::BIRDS_OF_PARADISE,
        index::STORM_CROW,
        index::LLANOWAR_ELVES,
    ];
    let mut e = lk::game_now(SEED, &board, &[], &[], &[]);
    let [birds, crow, elves] = [
        index::BIRDS_OF_PARADISE,
        index::STORM_CROW,
        index::LLANOWAR_ELVES,
    ]
    .map(|card| lk::obj(&e, P0, card));
    assert!(offers(&e, birds) && offers(&e, elves), "phased out");
    lk::next_main(&mut e, P0);
    assert!(!offers(&e, birds) && offers(&e, elves));
    let able = lk::attackers_offered(&mut e);
    assert!(able.contains(&elves) && !able.contains(&birds) && !able.contains(&crow));
    lk::next_main(&mut e, P0);
    assert!(offers(&e, birds), "phased out again");
    assert!(lk::attackers_offered(&mut e).contains(&crow));
}

/// Serra Bestiary (HML #23): "At the beginning of your upkeep, sacrifice this
/// Aura unless you pay {W}{W}. Enchanted creature can't attack or block, and
/// its activated abilities with {T} in their costs can't be activated." Below
/// rules revision 6 the last part was missing.
#[test]
fn serra_bestiary_stills_a_creature_until_the_upkeep() {
    let card = index::SERRA_BESTIARY;
    let sorcerer = index::PRODIGAL_SORCERER;
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[sorcerer, gray_ogre()], &[card], &[]);
        let [sorcerer, ogre] = [sorcerer, gray_ogre()].map(|card| lk::obj(&e, P1, card));
        lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
        lk::cast_at(&mut e, P0, card, &[sorcerer], &[]);
        let bestiary = lk::obj(&e, P0, card);
        pass_until(&mut e, |e| lk::in_own_main(e, P1));
        assert_eq!(offers(&e, sorcerer), revision == 5, "revision {revision}");
        assert_eq!(lk::attackers_offered(&mut e), [ogre]);
        lk::walk_paying(&mut e, |e| lk::in_own_main(e, P0));
        assert_eq!(lk::zone_of(&e, bestiary), Zone::Graveyard, "not paid for");
        pass_until(&mut e, |e| lk::in_own_main(e, P1));
        assert!(offers(&e, sorcerer));
    }
}

/// Crawlspace (ULG #124): "No more than two creatures can attack you each
/// combat." Below rules revision 6 it was a stub.
#[test]
fn crawlspace_lets_two_attackers_through() {
    let creatures = [gray_ogre(), index::GRIZZLY_BEARS, index::HILL_GIANT];
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let board = [index::CRAWLSPACE];
        let mut e = lk::game_at(revision, SEED, &board, &creatures, &[], &[]);
        pass_until(&mut e, |e| lk::in_own_main(e, P1));
        let able = lk::attackers_offered(&mut e);
        assert_eq!(able.len(), 3);
        let declare = |n: usize| PlayerAction::DeclareAttackers {
            attackers: able[..n]
                .iter()
                .map(|id| (*id, Defender::Player(P0)))
                .collect(),
        };
        assert_eq!(e.apply(P1, declare(3)).is_ok(), revision == 5);
        if revision > 5 {
            e.apply(P1, declare(2)).expect("two may attack");
        }
    }
}
