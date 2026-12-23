//! "You may tap any number of untapped creatures you control": each chosen
//! one is tapped. Below rules revision 6 only the first was, though all of
//! them counted for what comes of it.

use super::kit::{AFTER, Answers, BEFORE, play_out, plenty, walk};
#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use lk::{P0, P1};

type Game = Engine<RegistryLookup>;

/// How the choice of a card comes about.
#[derive(Clone, Copy)]
enum Way {
    /// It is cast.
    Cast,
    /// Its back face is cast, then player 1's bears stand by as it attacks.
    BackFaceAttacks,
    /// It attacks.
    Attacks,
}

/// What comes of the tapping, as a number that starts anywhere.
type Yield = fn(&Game, CardIndex, &[ObjectId]) -> i32;

/// A card, how its choice comes about, the two permanents tapped for it, and
/// what two of them yield.
struct Case {
    card: CardIndex,
    way: Way,
    tapped: CardIndex,
    yields: (Yield, i32),
}

/// Every creature type, so whatever creature a card asks for.
const ANYONE: CardIndex = index::UNIVERSAL_AUTOMATON;

const LIFE: Yield = |e, _, _| lk::life(e, P0);
const CARDS_IN_HAND: Yield = |e, _, _| i32::try_from(lk::cards_in_hand(e, P0)).unwrap();
const TOKENS: Yield = |e, _, _| i32::try_from(tokens_of(e, P0).len()).unwrap();
const POWER: Yield = |e, card, _| i32::from(power_of(e, lk::obj(e, P0, card)).unwrap());
const COUNTERS: Yield = |e, _, tapped| {
    let on = |id: &ObjectId| i32::from(counters_on(e, *id, CounterKind::P1P1));
    tapped.iter().map(on).sum()
};
const NOTHING: Yield = |_, _, _| 0;

const fn case(card: CardIndex, way: Way, tapped: CardIndex, yields: (Yield, i32)) -> Case {
    Case {
        card,
        way,
        tapped,
        yields,
    }
}

const CASES: &[Case] = &[
    case(index::DEVOUT_INVOCATION, Way::Cast, ANYONE, (TOKENS, 2)),
    case(
        index::GUILD_SUMMIT,
        Way::Cast,
        index::BOROS_GUILDGATE,
        (CARDS_IN_HAND, 2),
    ),
    case(index::HARMONY_OF_NATURE, Way::Cast, ANYONE, (LIFE, 8)),
    case(index::JADDI_LIFESTRIDER, Way::Cast, ANYONE, (LIFE, 4)),
    case(index::LEDEV_CHAMPION, Way::Attacks, ANYONE, (POWER, 2)),
    case(index::MARSHALING_THE_TROOPS, Way::Cast, ANYONE, (LIFE, 8)),
    case(
        index::MINAS_TIRITH_GARRISON,
        Way::Attacks,
        ANYONE,
        (CARDS_IN_HAND, 2),
    ),
    case(
        index::ORPHANS_OF_THE_WHEAT,
        Way::Attacks,
        ANYONE,
        (POWER, 2),
    ),
    case(
        index::PLARGG_DEAN_OF_CHAOS,
        Way::BackFaceAttacks,
        ANYONE,
        (NOTHING, 0),
    ),
    case(index::SIEGE_STRIKER, Way::Attacks, ANYONE, (POWER, 2)),
    case(index::URGE_TO_FEED, Way::Cast, ANYONE, (COUNTERS, 2)),
];

/// Attacks player 1 with player 0's `attacker` and leaves the trigger on the
/// stack.
fn attack_with(e: &mut Game, attacker: ObjectId) {
    let able = lk::attackers_offered(e);
    assert!(able.contains(&attacker));
    let attackers = vec![(attacker, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

/// How many of the two are tapped after both were chosen, and what they
/// yielded, by the rules of `revision`.
fn both_chosen(revision: u16, case: &Case) -> (usize, i32) {
    let mut board = vec![case.tapped, case.tapped];
    let mut hand = Vec::new();
    match case.way {
        Way::Cast | Way::BackFaceAttacks => hand.push(case.card),
        Way::Attacks => board.push(case.card),
    }
    if matches!(case.way, Way::BackFaceAttacks) {
        board.push(index::GRIZZLY_BEARS);
    }
    let theirs = [index::GRIZZLY_BEARS];
    let mut e = lk::game_at(revision, SEED, &board, &theirs, &hand, &[]);
    let two = all_on_battlefield(&e, P0, case.tapped);
    assert_eq!(two.len(), 2);
    // Urge to Feed has a target before it has anyone to tap.
    let mut pick = vec![lk::obj(&e, P1, index::GRIZZLY_BEARS)];
    pick.extend(&two);
    let answers = Answers::yes(&pick);

    match case.way {
        Way::Cast => {
            plenty(&mut e);
            cast_with_floating(&mut e, P0, case.card);
        }
        Way::BackFaceAttacks => {
            let mode = Some(CastModeKind::Face(1));
            super::kit::cast(&mut e, case.card, Answers { mode, ..answers });
            let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
            attack_with(&mut e, bears);
        }
        Way::Attacks => {
            let attacker = lk::obj(&e, P0, case.card);
            attack_with(&mut e, attacker);
        }
    }
    let (yields, _) = case.yields;
    let before = yields(&e, case.card, &two);
    play_out(&mut e, answers);
    let tapped = two.iter().filter(|id| lk::tapped(&e, **id)).count();
    (tapped, yields(&e, case.card, &two) - before)
}

/// Every card that taps any number of permanents, with two of them chosen,
/// by both rules.
#[test]
fn every_permanent_chosen_to_be_tapped_is() {
    let card = |case: &Case| case.card;
    walk(CASES, card, |case| {
        let (_, two) = case.yields;
        assert_eq!(both_chosen(BEFORE, case), (1, two), "before");
        assert_eq!(both_chosen(AFTER, case), (2, two), "after");
    });
}
