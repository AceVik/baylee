//! "Goblin creature you control" is a creature: a noncreature permanent, card
//! or spell with the subtype is not one (CR 308.2, 702.73a). Below rules
//! revision 6 these cards took it in.
//!
//! Firdoch Core is the case: a kindred artifact with changeling, so every
//! creature type and no creature. Universal Automaton is the same with the
//! card type, and every card takes it in by either rules.

use super::kit::{AFTER, Answers, BEFORE, cast, play_out, plenty, use_it, walk};
#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::turn::Step;
use lk::P0;

/// Whether `card` takes `candidate` in, by the rules of `revision`.
type Takes = fn(revision: u16, card: CardIndex, candidate: CardIndex) -> bool;

/// Every card the change reached, except two whose own tests have the table for
/// it: the filter of Cloud, Ex-SOLDIER left out "you control", and Zuberi,
/// Golden Feather plays the same by both rules.
const CARDS: &[(CardIndex, Takes)] = &[
    (index::AVENGERS_QUINJET, |r, card, it| {
        let mut e = table(r, &[], &[card, it]);
        let id = in_hand(&e, P0, it).unwrap();
        let asked = cast(&mut e, card, Answers::yes(&[id]));
        assert_eq!(
            asked.offered.contains(&id),
            lk::zone_of(&e, id) == Zone::Battlefield
        );
        asked.offered.contains(&id)
    }),
    (index::DUSK_LEGION_SERGEANT, |r, card, it| {
        let mut e = table(r, &[card, it], &[]);
        use_it(&mut e, card, 0, Answers::yes(&[]));
        has(&e, it, KeywordSet::PERSIST)
    }),
    (index::EARTH_KING_S_LIEUTENANT, |r, card, it| {
        let mut e = table(r, &[it], &[card]);
        cast(&mut e, card, Answers::yes(&[]));
        grown(&e, it)
    }),
    (index::ENDURING_SLIVER, |r, card, it| {
        let e = table(r, &[card, it], &[]);
        has(&e, it, KeywordSet::OUTLAST)
    }),
    (index::FIREWAKE_SLIVER, |r, card, it| {
        // The ability it gives itself: "Target Sliver creature gets +2/+2".
        let mut e = table(r, &[card, it], &[]);
        plenty(&mut e);
        let [sliver, id] = [card, it].map(|card| lk::obj(&e, P0, card));
        let ability_index = given(&e, sliver, card).unwrap();
        let source = sliver;
        e.apply(
            P0,
            PlayerAction::ActivateAbility {
                source,
                ability_index,
            },
        )
        .unwrap();
        play_out(&mut e, Answers::yes(&[id])).offered.contains(&id)
    }),
    (index::GALLIFREY_STANDS, |r, card, it| {
        let mut e = table(r, &[], &[card, it]);
        let id = in_hand(&e, P0, it).unwrap();
        cast(&mut e, card, Answers::yes(&[]));
        pass_until(&mut e, |e| {
            e.state().turn.step == Step::Upkeep && e.state().turn.active == P0 && !stack_is_empty(e)
        });
        play_out(&mut e, Answers::yes(&[id])).offered.contains(&id)
    }),
    (index::GISA_AND_GERALF, castable_from_the_graveyard),
    (index::GRIFFIN_RIDER, |r, card, it| {
        let e = table(r, &[card, it], &[]);
        has(&e, card, KeywordSet::FLYING)
    }),
    (index::HENRY_WU_IN_GEN_GENETICIST, |r, card, it| {
        let e = table(r, &[card, it], &[]);
        has(&e, it, KeywordSet::EXPLOIT)
    }),
    (index::HIGHLAND_BERSERKER, |r, card, it| {
        let mut e = table(r, &[it], &[card]);
        cast(&mut e, card, Answers::yes(&[]));
        has(&e, it, KeywordSet::FIRST_STRIKE)
    }),
    (index::INTREPID_PALEONTOLOGIST, |r, card, it| {
        let mut e = table(r, &[card], &[it]);
        let id = lk::into_graveyard(&mut e, P0, it);
        use_it(&mut e, card, 1, Answers::yes(&[id]));
        assert_eq!(lk::zone_of(&e, id), Zone::Exile);
        may_cast(&mut e, id)
    }),
    (index::JANDOR_FORTUNED_TRAVELER, |r, card, it| {
        given_an_ability(r, &[card, it, index::GRIZZLY_BEARS], it)
    }),
    (index::JORAGA_BARD, |r, card, it| {
        let mut e = table(r, &[it], &[card]);
        cast(&mut e, card, Answers::yes(&[]));
        has(&e, it, KeywordSet::VIGILANCE)
    }),
    (index::KAZUUL_WARLORD, |r, card, it| {
        let mut e = table(r, &[it], &[card]);
        cast(&mut e, card, Answers::yes(&[]));
        grown(&e, it)
    }),
    (index::LOWLAND_OAF, |r, card, it| {
        targeted_by_the_first_ability(r, card, it)
    }),
    (index::ORCHARD_WARDEN, |r, card, it| {
        let mut e = table(r, &[card], &[it]);
        !cast(&mut e, it, Answers::yes(&[])).may.is_empty()
    }),
    (index::ORIGIN_OF_THE_AVENGERS, |r, card, it| {
        let mut e = table(r, &[], &[card, it]);
        let id = in_hand(&e, P0, it).unwrap();
        cast(&mut e, card, Answers::yes(&[]));
        pass_until(&mut e, |e| {
            e.state().turn.step == Step::Main && e.state().turn.active == P0 && !stack_is_empty(e)
        });
        play_out(&mut e, Answers::yes(&[id])).offered.contains(&id)
    }),
    (index::PSIONIC_SLIVER, |r, card, it| {
        given_an_ability(r, &[card, it], it)
    }),
    (index::RIVAZ_OF_THE_CLAW, |r, card, it| {
        // "Whenever you cast a Dragon creature spell from your graveyard",
        // which Yawgmoth's Will lets any card be.
        let mut e = table(r, &[card], &[it, index::YAWGMOTH_S_WILL]);
        let id = lk::into_graveyard(&mut e, P0, it);
        cast(&mut e, index::YAWGMOTH_S_WILL, Answers::yes(&[]));
        assert!(may_cast(&mut e, id));
        e.apply(P0, PlayerAction::CastSpell { card: id }).unwrap();
        while let Pending::ChooseCastMode { player, .. } = *e.pending() {
            e.apply(player, PlayerAction::ChooseMode(0)).unwrap();
        }
        e.state().zones.list(ZoneLocation::Stack).len() == 2
    }),
    (index::SEASCAPE_AERIALIST, |r, card, it| {
        let mut e = table(r, &[it], &[card]);
        cast(&mut e, card, Answers::yes(&[]));
        has(&e, it, KeywordSet::FLYING)
    }),
    (index::STREAMBED_AQUITECTS, |r, card, it| {
        targeted_by_the_first_ability(r, card, it)
    }),
    (index::TOMB_TYRANT, |r, card, it| {
        // It needs three Zombie creature cards there and takes one at
        // random: with the three gone by then, only the candidate is left.
        let zombies = [index::UNIVERSAL_AUTOMATON; 3];
        let board = [card, index::GRIZZLY_BEARS];
        let mut e = table(r, &board, &[&[it][..], &zombies].concat());
        let id = lk::into_graveyard(&mut e, P0, it);
        let zombies = zombies.map(|card| lk::into_graveyard(&mut e, P0, card));
        let bears = [lk::obj(&e, P0, index::GRIZZLY_BEARS)];
        plenty(&mut e);
        activate(&mut e, P0, card, 1);
        lk::drive(&mut e, &bears, true, 0);
        let state = e.dev_state_mut(P0).unwrap();
        for zombie in zombies {
            state
                .move_object(
                    zombie,
                    ZoneLocation::Exile(P0),
                    baylee_engine::zone::ZonePosition::Top,
                    baylee_engine::event::Cause::Setup,
                )
                .unwrap();
        }
        play_out(&mut e, Answers::yes(&[]));
        lk::zone_of(&e, id) == Zone::Battlefield
    }),
    (index::URGE_TO_FEED, |r, card, it| {
        let mut e = table(r, &[it, index::GRIZZLY_BEARS], &[card]);
        let picks = [index::GRIZZLY_BEARS, it].map(|card| lk::obj(&e, P0, card));
        cast(&mut e, card, Answers::yes(&picks));
        let tapped = lk::tapped(&e, picks[1]);
        assert_eq!(grown(&e, it), tapped);
        tapped
    }),
    (index::UUGGUU_THE_OMNIPLASM, |r, card, it| {
        let mut e = table(r, &[card, it], &[]);
        let id = lk::obj(&e, P0, it);
        kill(&mut e, id);
        tokens_of(&e, P0).len() == 2
    }),
    (index::VILLAGE_CANNIBALS, |r, card, it| {
        let mut e = table(r, &[card, it], &[]);
        let id = lk::obj(&e, P0, it);
        kill(&mut e, id);
        grown(&e, card)
    }),
];

/// Player 0's first main phase with this board and hand.
fn table(revision: u16, board: &[CardIndex], hand: &[CardIndex]) -> Engine<RegistryLookup> {
    lk::game_at(revision, SEED, board, &[], hand, &[])
}

fn has(e: &Engine<RegistryLookup>, card: CardIndex, keyword: KeywordSet) -> bool {
    keywords(e, lk::obj(e, P0, card)).contains(keyword)
}

/// Whether a +1/+1 counter lies on `card`.
fn grown(e: &Engine<RegistryLookup>, card: CardIndex) -> bool {
    counters_on(e, lk::obj(e, P0, card), CounterKind::P1P1) > 0
}

/// Whether player 0 may cast `id` now, with mana for anything.
fn may_cast(e: &mut Engine<RegistryLookup>, id: ObjectId) -> bool {
    plenty(e);
    matches!(e.pending(), Pending::Priority { legal, .. } if legal.castable.contains(&id))
}

fn castable_from_the_graveyard(revision: u16, card: CardIndex, candidate: CardIndex) -> bool {
    let mut e = table(revision, &[card], &[candidate]);
    let id = lk::into_graveyard(&mut e, P0, candidate);
    may_cast(&mut e, id)
}

/// Whether `candidate` offers an ability beyond those it prints.
fn given_an_ability(revision: u16, board: &[CardIndex], candidate: CardIndex) -> bool {
    let mut e = table(revision, board, &[]);
    plenty(&mut e);
    given(&e, lk::obj(&e, P0, candidate), candidate).is_some()
}

/// The first ability `id` offers beyond those its card prints.
fn given(e: &Engine<RegistryLookup>, id: ObjectId, card: CardIndex) -> Option<u32> {
    let printed = baylee_cards::by_index(card).unwrap().abilities.len();
    let Pending::Priority { legal, .. } = e.pending() else {
        panic!("priority expected, got {:?}", e.pending())
    };
    legal.abilities.iter().find_map(|(source, ability)| {
        let beyond = usize::try_from(*ability).unwrap() >= printed;
        (*source == id && beyond).then_some(*ability)
    })
}

/// Whether the first ability of `card` may target `candidate`, with nothing
/// else there for it.
fn targeted_by_the_first_ability(revision: u16, card: CardIndex, candidate: CardIndex) -> bool {
    let mut e = table(revision, &[card, candidate], &[]);
    let id = lk::obj(&e, P0, candidate);
    lk::offered(&e, card, P0, 0)
        && use_it(&mut e, card, 0, Answers::yes(&[id]))
            .offered
            .contains(&id)
}

/// Every card of the list with a creature of the type and with a noncreature
/// permanent or card of it, by both rules.
#[test]
fn a_creature_of_a_type_is_a_creature() {
    let card = |case: &(CardIndex, Takes)| case.0;
    walk(CARDS, card, |&(card, takes)| {
        let artifact = index::FIRDOCH_CORE;
        let creature = index::UNIVERSAL_AUTOMATON;
        assert!(takes(AFTER, card, creature), "a creature, after");
        assert!(!takes(AFTER, card, artifact), "no creature, after");
        assert!(takes(BEFORE, card, creature), "a creature, before");
        assert!(takes(BEFORE, card, artifact), "no creature, before");
    });
}
