//! "You may search your library": who declines has not searched, so nobody
//! sees the library and it is not shuffled. Below rules revision 6 these cards
//! searched and shuffled without asking. "Search your library", with no "may",
//! is no offer; two cards asked all the same.

use super::kit::{AFTER, Answers, BEFORE, cast, play_out, use_it, walk};
#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use baylee_engine::event::GameEvent;
use baylee_engine::turn::Step;
use lk::{P0, P1};

/// How the search of a card comes about.
#[derive(Clone, Copy)]
enum Way {
    /// It is cast from hand; the spell or its enters trigger searches.
    Cast,
    /// The second mode alone is cast from hand.
    SecondMode,
    /// The ability of this index is activated on the battlefield.
    Use(u32),
    /// The ability of this index is activated in the hand.
    UseFromHand(u32),
    /// It dies.
    Dies,
    /// Player 0's next upkeep begins, and player 1 controls more lands.
    Upkeep,
    /// It is an Aura on a creature that deals combat damage to player 1.
    Connects,
    /// It is cast after these.
    After(&'static [CardIndex]),
    /// These are cast while it is on the battlefield.
    Watching(&'static [CardIndex]),
}

/// A card, how it searches, and who may do so.
type Case = (CardIndex, Way, &'static [PlayerId]);

/// Every card the change reached.
const CARDS: &[Case] = &[
    // The spell or the enters trigger, player 0 for themselves.
    (index::COURIER_OF_COMESTIBLES, Way::Cast, &[P0]),
    (index::DUNE_MOVER, Way::Cast, &[P0]),
    (index::FLAMEKIN_HARBINGER, Way::Cast, &[P0]),
    (index::GENERAL_TAZRI, Way::Cast, &[P0]),
    (index::GUIDELIGHT_PATHMAKER, Way::Cast, &[P0]),
    (index::MYR_KINSMITH, Way::Cast, &[P0]),
    (index::OLD_THRUSH, Way::Cast, &[P0]),
    (index::PRIMEVAL_TITAN, Way::Cast, &[P0]),
    (index::RANGER_CAPTAIN_OF_EOS, Way::Cast, &[P0]),
    (index::RECRUITER_OF_THE_GUARD, Way::Cast, &[P0]),
    (index::SPELLSEEKER, Way::Cast, &[P0]),
    (index::YAVIMAYA_GRANGER, Way::Cast, &[P0]),
    (
        index::SIFT_THROUGH_SANDS,
        Way::After(&[index::PEER_THROUGH_DEPTHS, index::REACH_THROUGH_MISTS]),
        &[P0],
    ),
    // Each player, or each opponent.
    (index::BOLDWYR_HEAVYWEIGHTS, Way::Cast, &[P1]),
    (index::BORDERLAND_EXPLORER, Way::Cast, &[P0, P1]),
    (index::JUNGLE_WAYFINDER, Way::Cast, &[P0, P1]),
    (index::OLD_GROWTH_DRYADS, Way::Cast, &[P1]),
    // The controller of what is destroyed, exiled or sacrificed.
    (index::ARCUM_DAGSSON, Way::Use(0), &[P1]),
    (index::ASSASSIN_S_TROPHY, Way::Cast, &[P1]),
    (index::AVENGERS_DISASSEMBLED, Way::SecondMode, &[P1]),
    (index::BOSEIJU_WHO_ENDURES, Way::UseFromHand(1), &[P1]),
    (index::C_70_000_LIGHT_YEARS_FROM_HOME, Way::Cast, &[P1]),
    (index::CLEANSING_WILDFIRE, Way::Cast, &[P1]),
    (index::DEMOLITION_FIELD, Way::Use(1), &[P1, P0]),
    (index::GEOMANCER_S_GAMBIT, Way::Cast, &[P1]),
    (index::GHOST_QUARTER, Way::Use(1), &[P1]),
    (index::PRICE_OF_FREEDOM, Way::Cast, &[P1]),
    (index::SANDWORM, Way::Cast, &[P1]),
    (index::VOLATILE_FAULT, Way::Use(1), &[P1]),
    (index::WHITE_ORCHID_PHANTOM, Way::Cast, &[P1]),
    // Other triggers.
    (index::FLAGSTONES_OF_TROKAIR, Way::Dies, &[P0]),
    (index::NOBLE_BENEFACTOR, Way::Dies, &[P0, P1]),
    (index::VETERAN_EXPLORER, Way::Dies, &[P0, P1]),
    (index::OATH_OF_LIEGES, Way::Upkeep, &[P0]),
    (index::ONE_WITH_NATURE, Way::Connects, &[P0]),
    (
        index::CHARITABLE_LEVY,
        Way::Watching(&[index::SOL_RING, index::SOL_RING, index::SOL_RING]),
        &[P0],
    ),
];

/// Asked by the rules of revision 5 too: no release held these cards without the
/// question, so they have no older definition.
const ALWAYS_ASKED: &[CardIndex] = &[
    index::CHARITABLE_LEVY,
    index::DUNE_MOVER,
    index::MYR_KINSMITH,
];

/// What a game of one card came to.
#[derive(PartialEq, Eq, Debug)]
struct Outcome {
    /// Who was asked whether they search.
    asked: Vec<PlayerId>,
    /// Who searched their library.
    searched: Vec<PlayerId>,
    /// The players whose library is no longer in its old order.
    shuffled: Vec<PlayerId>,
}

fn libraries(e: &Engine<RegistryLookup>) -> [Vec<ObjectId>; 2] {
    [P0, P1].map(|seat| e.state().zones.list(ZoneLocation::Library(seat)).clone())
}

/// Plays `card` at the rules of `revision`; whoever is asked says `may`.
fn played(revision: u16, card: CardIndex, way: Way, may: bool) -> Outcome {
    let mut board = vec![index::GRIZZLY_BEARS];
    let mut hand = vec![index::FOREST];
    match way {
        Way::Use(_) | Way::Dies => board.push(card),
        Way::Cast | Way::SecondMode | Way::UseFromHand(_) | Way::Upkeep | Way::Connects => {
            hand.push(card);
        }
        Way::After(first) => {
            hand.push(card);
            hand.extend(first);
        }
        Way::Watching(then) => {
            board.push(card);
            hand.extend(then);
        }
    }
    let theirs = [index::KARPLUSAN_FOREST, index::ORNITHOPTER];
    let mut e = lk::game_at(revision, SEED, &board, &theirs, &hand, &[index::FOREST]);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    // What player 1 has is there to be destroyed, each Forest to be discarded.
    let mut pick = theirs.map(|card| lk::obj(&e, P1, card)).to_vec();
    pick.extend([P0, P1].map(|seat| in_hand(&e, seat, index::FOREST).unwrap()));
    let answers = Answers {
        may,
        ..Answers::yes(&pick)
    };
    let events = e.state().journal.entries().len();
    let mut before = libraries(&e);

    let asked = match way {
        Way::Cast => cast(&mut e, card, answers),
        Way::SecondMode => {
            let mode = Some(CastModeKind::Modes(0b10));
            cast(&mut e, card, Answers { mode, ..answers })
        }
        Way::Use(index) | Way::UseFromHand(index) => use_it(&mut e, card, index, answers),
        Way::Dies => {
            let dying = lk::obj(&e, P0, card);
            baylee_engine::sba::destroy(e.dev_state_mut(P0).unwrap(), dying);
            e.apply(P0, PlayerAction::PassPriority).unwrap();
            play_out(&mut e, answers)
        }
        Way::Upkeep => {
            cast(&mut e, card, answers);
            pass_until(&mut e, |e| {
                e.state().turn.step == Step::Upkeep
                    && e.state().turn.active == P0
                    && !matches!(e.pending(), Pending::Priority { .. })
            });
            before = libraries(&e);
            play_out(&mut e, answers)
        }
        Way::Connects => {
            let pick = [bears];
            cast(&mut e, card, Answers::yes(&pick));
            lk::attack(&mut e, &pick);
            lk::block(&mut e, &[]);
            pass_until(&mut e, |e| !stack_is_empty(e));
            play_out(&mut e, answers)
        }
        Way::After(first) => {
            for card in first {
                cast(&mut e, *card, answers);
            }
            before = libraries(&e);
            cast(&mut e, card, answers)
        }
        Way::Watching(then) => {
            let (last, first) = then.split_last().unwrap();
            for card in first {
                cast(&mut e, *card, answers);
            }
            cast(&mut e, *last, answers)
        }
    };

    let searched = |seat: &PlayerId| {
        e.state().journal.entries()[events..].iter().any(
            |entry| matches!(entry.event, GameEvent::LibrarySearched { player } if player == *seat),
        )
    };
    // A card drawn or found has left the library; the rest keeps its order
    // unless it was shuffled.
    let shuffled = |seat: &PlayerId| {
        let now = &libraries(&e)[usize::from(seat.get())];
        let mut old = before[usize::from(seat.get())].clone();
        old.retain(|id| now.contains(id));
        old != *now
    };
    Outcome {
        asked: asked.may,
        searched: [P0, P1].into_iter().filter(searched).collect(),
        shuffled: [P0, P1].into_iter().filter(shuffled).collect(),
    }
}

/// Every card of the list, declined and accepted, by both rules.
#[test]
fn a_search_a_card_offers_is_asked_for_first() {
    let card = |case: &Case| case.0;
    walk(CARDS, card, |&(card, way, players)| {
        let outcome = |asked: &[PlayerId], searching: bool| {
            let mut searched = if searching { players.to_vec() } else { vec![] };
            searched.sort();
            Outcome {
                asked: asked.to_vec(),
                shuffled: searched.clone(),
                searched,
            }
        };
        let no = played(AFTER, card, way, false);
        assert_eq!(no, outcome(players, false), "declined");
        let yes = played(AFTER, card, way, true);
        assert_eq!(yes, outcome(players, true), "accepted");
        let before = played(BEFORE, card, way, false);
        if ALWAYS_ASKED.contains(&card) {
            assert_eq!(before, no, "asked before too");
        } else {
            assert_eq!(before, outcome(&[], true), "before");
        }
    });
}

/// Cards that say "search your library and/or graveyard" and offer nothing.
const ORDERED: &[Case] = &[
    (index::CAPTAIN_KIRK_BOLDLY_GOING, Way::Cast, &[P0]),
    (index::TALE_OF_MOMO, Way::Cast, &[P0]),
];

/// Nobody is asked by the rules of revision 6; before, a player could decline.
#[test]
fn a_search_a_card_orders_is_not_asked_for() {
    let card = |case: &Case| case.0;
    walk(ORDERED, card, |&(card, way, players)| {
        let after = Outcome {
            asked: vec![],
            searched: players.to_vec(),
            shuffled: players.to_vec(),
        };
        assert_eq!(played(AFTER, card, way, false), after, "after");
        let before = Outcome {
            asked: players.to_vec(),
            searched: vec![],
            shuffled: vec![],
        };
        assert_eq!(played(BEFORE, card, way, false), before, "before");
    });
}
