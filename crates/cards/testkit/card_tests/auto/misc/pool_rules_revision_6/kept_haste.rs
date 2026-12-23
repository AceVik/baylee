//! "That token gains haste": no end is printed, so it has none (CR 611.2a).
//! Below rules revision 6 these cards ended it with the turn. The tokens are
//! gone in the end step, so the walk takes away the delayed trigger that would
//! do it and looks at them in the next turn.

use super::kit::{AFTER, Answers, BEFORE, cast, play_out, use_it, walk};
#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_engine::choice::CastModeKind;
use baylee_engine::turn::Step;
use lk::{P0, P1};

type Game = Engine<RegistryLookup>;

/// A card, what player 0 has on the battlefield and in hand, what player 1
/// has, and how the tokens are made in player 0's turn.
struct Case {
    card: CardIndex,
    board: &'static [CardIndex],
    hand: &'static [CardIndex],
    theirs: &'static [CardIndex],
    make: fn(&mut Game),
    tokens: usize,
}

const BEARS: CardIndex = index::GRIZZLY_BEARS;
const THOPTER: CardIndex = index::ORNITHOPTER;

fn mine(e: &Game, card: CardIndex) -> [ObjectId; 1] {
    [lk::obj(e, P0, card)]
}

/// Uses the ability of this index on player 0's `target`.
fn copy_with(e: &mut Game, card: CardIndex, ability: u32, target: CardIndex) {
    let pick = mine(e, target);
    use_it(e, card, ability, Answers::yes(&pick));
}

/// Waits for the beginning of combat, whose trigger copies player 0's bears.
fn at_combat(e: &mut Game) {
    pass_until(e, |e| {
        e.state().turn.step == Step::CombatBegin
            && (!stack_is_empty(e) || !matches!(e.pending(), Pending::Priority { .. }))
    });
    let pick: Vec<ObjectId> = on_battlefield(e, P0, BEARS).into_iter().collect();
    play_out(e, Answers::yes(&pick));
}

const CASES: &[Case] = &[
    Case {
        card: index::FELHIDE_SPIRITBINDER,
        board: &[index::FELHIDE_SPIRITBINDER, BEARS],
        hand: &[index::TWIDDLE],
        theirs: &[],
        make: |e| {
            let [binder] = mine(e, index::FELHIDE_SPIRITBINDER);
            let state = e.dev_state_mut(P0).unwrap();
            state
                .object_mut(binder)
                .unwrap()
                .status
                .insert(Status::TAPPED);
            e.refresh_offer();
            let pick = [binder, lk::obj(e, P0, BEARS)];
            cast(e, index::TWIDDLE, Answers::yes(&pick));
        },
        tokens: 1,
    },
    Case {
        card: index::FELDON_OF_THE_THIRD_PATH,
        board: &[index::FELDON_OF_THE_THIRD_PATH],
        hand: &[BEARS],
        theirs: &[],
        make: |e| {
            let pick = [lk::into_graveyard(e, P0, BEARS)];
            use_it(e, index::FELDON_OF_THE_THIRD_PATH, 0, Answers::yes(&pick));
        },
        tokens: 1,
    },
    Case {
        card: index::FLAMESHADOW_CONJURING,
        board: &[index::FLAMESHADOW_CONJURING],
        hand: &[THOPTER],
        theirs: &[],
        make: |e| {
            cast(e, THOPTER, Answers::yes(&[]));
        },
        tokens: 1,
    },
    Case {
        card: index::SAHEELI_RAI,
        board: &[index::SAHEELI_RAI, BEARS],
        hand: &[],
        theirs: &[],
        make: |e| copy_with(e, index::SAHEELI_RAI, 1, BEARS),
        tokens: 1,
    },
    Case {
        card: index::INALLA_ARCHMAGE_RITUALIST,
        board: &[index::INALLA_ARCHMAGE_RITUALIST],
        hand: &[index::FUGITIVE_WIZARD],
        theirs: &[],
        make: |e| {
            cast(e, index::FUGITIVE_WIZARD, Answers::yes(&[]));
        },
        tokens: 1,
    },
    Case {
        card: index::KINDRED_CHARGE,
        board: &[BEARS, BEARS],
        hand: &[index::KINDRED_CHARGE],
        theirs: &[],
        make: |e| {
            cast(e, index::KINDRED_CHARGE, Answers::yes(&[]));
        },
        tokens: 2,
    },
    Case {
        card: index::HATE_MIRAGE,
        board: &[],
        hand: &[index::HATE_MIRAGE],
        theirs: &[BEARS, THOPTER],
        make: |e| {
            let pick = [BEARS, THOPTER].map(|card| lk::obj(e, P1, card));
            cast(e, index::HATE_MIRAGE, Answers::yes(&pick));
        },
        tokens: 2,
    },
    Case {
        card: index::MIRROR_MARCH,
        board: &[index::MIRROR_MARCH],
        hand: &[THOPTER; 7],
        theirs: &[],
        make: |e| {
            // Each flips until one is lost: cast until one was won.
            while tokens_of(e, P0).is_empty() {
                cast(e, THOPTER, Answers::yes(&[]));
            }
        },
        tokens: 0,
    },
    Case {
        card: index::MOLTEN_ECHOES,
        board: &[],
        hand: &[index::MOLTEN_ECHOES, BEARS],
        theirs: &[],
        make: |e| {
            cast(e, index::MOLTEN_ECHOES, Answers::yes(&[]));
            cast(e, BEARS, Answers::yes(&[]));
        },
        tokens: 1,
    },
    Case {
        card: index::RIONYA_FIRE_DANCER,
        board: &[index::RIONYA_FIRE_DANCER, BEARS],
        hand: &[],
        theirs: &[],
        make: at_combat,
        tokens: 1,
    },
    Case {
        card: index::CABARETTI_CONFLUENCE,
        board: &[BEARS],
        hand: &[index::CABARETTI_CONFLUENCE],
        theirs: &[],
        make: |e| {
            let pick = mine(e, BEARS);
            let mode = Some(CastModeKind::RepeatedModes(3));
            let answers = Answers::yes(&pick);
            cast(e, index::CABARETTI_CONFLUENCE, Answers { mode, ..answers });
        },
        tokens: 3,
    },
    Case {
        card: index::DETERMINED_ITERATION,
        board: &[index::DETERMINED_ITERATION],
        hand: &[index::RAISE_THE_ALARM],
        theirs: &[],
        make: |e| {
            cast(e, index::RAISE_THE_ALARM, Answers::yes(&[]));
            at_combat(e);
        },
        tokens: 1,
    },
    Case {
        card: index::JAXIS_THE_TROUBLEMAKER,
        board: &[index::JAXIS_THE_TROUBLEMAKER, BEARS],
        hand: &[index::FOREST],
        theirs: &[],
        make: |e| copy_with(e, index::JAXIS_THE_TROUBLEMAKER, 0, BEARS),
        tokens: 1,
    },
    Case {
        card: index::ORTHION_HERO_OF_LAVABRINK,
        board: &[index::ORTHION_HERO_OF_LAVABRINK, BEARS],
        hand: &[],
        theirs: &[],
        make: |e| copy_with(e, index::ORTHION_HERO_OF_LAVABRINK, 0, BEARS),
        tokens: 1,
    },
    Case {
        card: index::ORTHION_HERO_OF_LAVABRINK,
        board: &[index::ORTHION_HERO_OF_LAVABRINK, BEARS],
        hand: &[],
        theirs: &[],
        make: |e| copy_with(e, index::ORTHION_HERO_OF_LAVABRINK, 1, BEARS),
        tokens: 5,
    },
    Case {
        card: index::SAHEELI_THE_SUN_S_BRILLIANCE,
        board: &[index::SAHEELI_THE_SUN_S_BRILLIANCE, BEARS],
        hand: &[],
        theirs: &[],
        make: |e| copy_with(e, index::SAHEELI_THE_SUN_S_BRILLIANCE, 0, BEARS),
        tokens: 1,
    },
    Case {
        card: index::TEMPESTRA_DAME_OF_GAMES,
        board: &[index::TEMPESTRA_DAME_OF_GAMES, BEARS, THOPTER],
        hand: &[],
        theirs: &[],
        make: |e| copy_with(e, index::TEMPESTRA_DAME_OF_GAMES, 0, BEARS),
        tokens: 1,
    },
    Case {
        card: index::CHROME_DOME,
        board: &[index::CHROME_DOME, THOPTER],
        hand: &[],
        theirs: &[],
        make: |e| copy_with(e, index::CHROME_DOME, 1, THOPTER),
        tokens: 1,
    },
    Case {
        card: index::VENSER_FERVENT_FORGER,
        board: &[],
        hand: &[index::VENSER_FERVENT_FORGER],
        theirs: &[BEARS],
        make: |e| {
            let pick = [lk::obj(e, P1, BEARS)];
            let mode = Some(CastModeKind::Mode(1));
            let answers = Answers::yes(&pick);
            cast(e, index::VENSER_FERVENT_FORGER, Answers { mode, ..answers });
        },
        tokens: 2,
    },
    Case {
        card: index::BLASTONEURON,
        board: &[],
        hand: &[index::BLASTONEURON, BEARS],
        theirs: &[],
        make: |e| {
            let pick = [lk::into_graveyard(e, P0, BEARS)];
            cast(e, index::BLASTONEURON, Answers::yes(&pick));
        },
        tokens: 1,
    },
    Case {
        card: index::DOMINION_INFILTRATION,
        board: &[],
        hand: &[index::DOMINION_INFILTRATION],
        theirs: &[BEARS, THOPTER],
        make: |e| {
            let pick = [BEARS, THOPTER].map(|card| lk::obj(e, P1, card));
            cast(e, index::DOMINION_INFILTRATION, Answers::yes(&pick));
        },
        tokens: 2,
    },
];

/// The tokens the case makes and those of them that still have haste in
/// player 1's turn, by the rules of `revision`.
fn hasty_a_turn_later(revision: u16, case: &Case) -> (usize, usize) {
    let mut e = lk::game_at(revision, SEED, case.board, case.theirs, case.hand, &[]);
    (case.make)(&mut e);
    let hasty = |e: &Game, id: &ObjectId| keywords(e, *id).contains(KeywordSet::HASTE);
    let mut made = tokens_of(&e, P0);
    made.retain(|id| hasty(&e, id));

    e.dev_state_mut(P0).unwrap().delayed.clear();
    lk::to_step(&mut e, P1, Step::Upkeep);
    let still = tokens_of(&e, P0);
    assert!(made.iter().all(|id| still.contains(id)), "a token is gone");
    (made.len(), made.iter().filter(|id| hasty(&e, id)).count())
}

/// Every card of the list, by both rules: each token it makes has haste, and
/// from revision 6 on it still has it a turn later.
#[test]
fn a_token_keeps_the_haste_no_end_is_printed_for() {
    let card = |case: &Case| case.card;
    walk(CASES, card, |case| {
        let (made, before) = hasty_a_turn_later(BEFORE, case);
        let expected = if case.tokens == 0 { made } else { case.tokens };
        assert!(made > 0);
        assert_eq!((made, before), (expected, 0), "before");
        let after = hasty_a_turn_later(AFTER, case);
        assert_eq!(after, (expected, expected), "after");
    });
}
