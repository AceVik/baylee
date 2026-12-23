//! A player who concedes at a choice an effect asks of them. The controller of
//! the effect names somebody else for it (CR 800.4g), what each player does in
//! turn the next one does, a price is not paid (CR 800.4f), and what the
//! effect says afterwards still happens.

use super::*;
use crate::choice::ChoicePrompt;
use baylee_cards_dsl::{
    Amount, CostPart, Filter, ManaDistribution, ManaSource, MultiPlayerChoice,
    MultiPlayerChoiceAggregate, NumberChoiceKind, PlayerFilter, PlayerRel, SecretNumberChoice,
    VariablePayKind, ZoneSel,
};
use baylee_core::mana::ManaColor;

const TOOL: u32 = 99_790;
const BEAR: u32 = 99_791;

/// What every ability says after its question: the players still there gain 1.
const AFTERWARDS: Effect = Effect::GainLifeFor {
    amount: Amount::Fixed(1),
    who: PlayerRel::EachPlayer,
};
const fn gains(who: PlayerRel, amount: u32) -> Effect {
    Effect::GainLifeFor {
        amount: Amount::Fixed(amount),
        who,
    }
}

const MODES: u32 = 0;
const NUMBERS: u32 = 1;
const BID: u32 = 2;
const EACH_MANA: u32 = 3;
const NUMBER: u32 = 4;
const PILES: u32 = 5;
const REVEAL: u32 = 6;
const GIVE_UP: u32 = 7;
const PLAYER: u32 = 8;
const ROTATE: u32 = 9;
const COLOR: u32 = 10;
const PAY_OR: u32 = 11;
const PRICE: u32 = 12;
const GUESS: u32 = 13;
static TOOLS: &[AbilityDef] = &[
    free(
        &[
            Effect::PlayersChooseMode(MultiPlayerChoice {
                players: PlayerRel::EachPlayer,
                labels: &["ten", "hundred"],
                branches: &[
                    &[gains(PlayerRel::EventPlayer, 10)],
                    &[gains(PlayerRel::EventPlayer, 100)],
                ],
                secret: true,
                aggregate: MultiPlayerChoiceAggregate::PerModeChooser,
            }),
            AFTERWARDS,
        ],
        None,
    ),
    free(
        &[
            Effect::SecretChooseNumbers(SecretNumberChoice {
                players: PlayerRel::EachPlayer,
                min: Amount::Fixed(1),
                max: Amount::Fixed(5),
                on_each: &[Effect::GainLifeFor {
                    amount: Amount::ResolutionChosenNumber,
                    who: PlayerRel::EventPlayer,
                }],
                on_highest: &[],
                on_lowest: &[],
                on_not_lowest: &[],
                on_matched: &[],
                on_unmatched: &[],
                remember_highest: false,
            }),
            AFTERWARDS,
        ],
        None,
    ),
    free(
        &[
            Effect::RepeatEachPlayerPayUntilNone {
                kind: VariablePayKind::Life,
                max_per_player: Amount::Fixed(3),
                then_per_player: &[],
            },
            AFTERWARDS,
        ],
        None,
    ),
    free(
        &[
            Effect::AddManaChoiceFor {
                who: PlayerRel::EachPlayer,
                source: ManaSource::Choice(&[ManaColor::Red, ManaColor::Green]),
                amount: Amount::Fixed(1),
                distribution: ManaDistribution::OneColor,
                restriction: None,
            },
            AFTERWARDS,
        ],
        None,
    ),
    free(
        &[
            Effect::ChooseNumberEx {
                chooser: PlayerRel::Opponent,
                min: Amount::Fixed(1),
                max: Amount::Fixed(9),
                prompt: NumberChoiceKind::Choice,
                pay_cost: None,
                then: &[Effect::GainLife {
                    amount: Amount::ResolutionChosenNumber,
                }],
            },
            AFTERWARDS,
        ],
        None,
    ),
    free(
        &[
            Effect::SeparateIntoTwoPiles {
                separator: PlayerRel::Opponent,
                pile_chooser: PlayerRel::Opponent,
                zone: ZoneSel::Battlefield,
                filter: &Filter::YOUR_CREATURE,
                only_found: false,
                chosen_pile: &[Effect::RepeatEachObject {
                    zone: ZoneSel::Battlefield,
                    filter: &Filter::Any,
                    only_found: true,
                    then: &[Effect::SacrificeEvent],
                }],
                unchosen_pile: &[],
            },
            AFTERWARDS,
        ],
        None,
    ),
    free(&[Effect::RevealAndSeparate { count: 4 }, AFTERWARDS], None),
    free(
        &[
            Effect::SacrificeChosenByOpponent {
                player: PlayerRel::You,
                filter: &Filter::CREATURE,
            },
            AFTERWARDS,
        ],
        None,
    ),
    free(
        &[
            Effect::ChoosePlayerEx {
                chooser: PlayerRel::Opponent,
                filter: PlayerFilter::Among(PlayerRel::EachPlayer),
                random: false,
                remember: false,
                if_none: &[],
                then: &[gains(PlayerRel::Chosen, 10)],
            },
            AFTERWARDS,
        ],
        None,
    ),
    free(&[Effect::ControlRotation, AFTERWARDS], None),
    free(&[Effect::ChooseColor, AFTERWARDS], None),
    free(
        &[
            Effect::PlayerMayPayOneOfCostsOr {
                player: PlayerRel::Opponent,
                costs: &[CostPart::PayLife(1), CostPart::PayLife(2)],
                otherwise: &[gains(PlayerRel::You, 10)],
            },
            AFTERWARDS,
        ],
        None,
    ),
    free(
        &[
            Effect::ChooseNumberEx {
                chooser: PlayerRel::Opponent,
                min: Amount::Fixed(0),
                max: Amount::Fixed(9),
                prompt: NumberChoiceKind::Choice,
                pay_cost: Some(VariablePayKind::Life),
                then: &[Effect::GainLife {
                    amount: Amount::ResolutionChosenNumber,
                }],
            },
            AFTERWARDS,
        ],
        None,
    ),
    free(
        &[
            Effect::SecretNumberGuess {
                min: 1,
                max: 5,
                track_used_on_source: false,
                guesser: PlayerRel::Opponent,
                on_correct: &[],
                on_wrong: &[gains(PlayerRel::Chosen, 10)],
            },
            AFTERWARDS,
        ],
        None,
    ),
];

const fn seat(index: u8) -> PlayerId {
    PlayerId::new(index)
}

/// Every seat holds the Tool and two Bears; it is `active`'s main phase.
fn table<const N: usize>(revision: u16, active: PlayerId) -> Bench {
    let mut engine = bench_at(
        revision,
        790,
        vec![
            card(
                TOOL,
                face("Tool", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                TOOLS,
            ),
            card(
                BEAR,
                creature_face("Bear", "{0}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        std::array::from_fn::<_, N, _>(|_| Seat::with(&[TOOL, BEAR, BEAR])),
    );
    to_main(&mut engine, active);
    engine
}

const NOW: u16 = baylee_core::preset::RULES_REVISION;

/// `of` activates `ability` of their own Tool.
fn tool(engine: &mut Bench, of: PlayerId, ability: u32) {
    let tool = objects(engine, ZoneLocation::Battlefield, TOOL)
        .into_iter()
        .find(|id| engine.state().object(*id).unwrap().owner == of)
        .expect("their Tool");
    activate(engine, of, tool, ability);
}

/// Walks to the next question that is no priority, which is `who`'s.
#[track_caller]
fn asked(engine: &mut Bench, who: PlayerId) -> Pending {
    walk_until(engine, |e| !matches!(e.pending(), Pending::Priority { .. }));
    let pending = engine.pending().clone();
    assert_eq!(pending.asked(), Some(who), "{pending:?}");
    pending
}

#[track_caller]
fn say(engine: &mut Bench, who: PlayerId, action: PlayerAction) {
    engine.apply(who, action).expect("an answer");
}

#[track_caller]
fn leaves(engine: &mut Bench, who: PlayerId) {
    say(engine, who, PlayerAction::Concede);
}

fn bears(engine: &Bench, of: PlayerId) -> Vec<ObjectId> {
    objects(engine, ZoneLocation::Battlefield, BEAR)
        .into_iter()
        .filter(|id| engine.state().object(*id).unwrap().controller == of)
        .collect()
}

/// The life of the players at `seats` once what resolved is over.
#[track_caller]
fn lives(engine: &mut Bench, seats: &[u8]) -> Vec<i32> {
    walk_until(engine, |e| e.state().zones.stack_is_empty());
    assert!(
        matches!(engine.pending(), Pending::Priority { .. }),
        "{:?}",
        engine.pending()
    );
    seats.iter().map(|&s| life(engine, seat(s))).collect()
}

/// Each player chooses a mode; the ones who stay get theirs.
#[test]
fn the_next_player_chooses_a_mode_when_one_leaves() {
    let mode = PlayerAction::ChooseMode;
    let mut engine = table::<3>(NOW, me());
    tool(&mut engine, me(), MODES);
    asked(&mut engine, me());
    say(&mut engine, me(), mode(1));
    asked(&mut engine, them());
    leaves(&mut engine, them());
    asked(&mut engine, seat(2));
    say(&mut engine, seat(2), mode(0));
    assert_eq!(lives(&mut engine, &[0, 2]), [121, 31]);

    // The last one asked: what the others chose is done all the same.
    let mut engine = table::<3>(NOW, me());
    tool(&mut engine, me(), MODES);
    for who in [me(), them()] {
        asked(&mut engine, who);
        say(&mut engine, who, mode(0));
    }
    asked(&mut engine, seat(2));
    leaves(&mut engine, seat(2));
    assert_eq!(lives(&mut engine, &[0, 1]), [31, 31]);
}

/// `COMPAT(rules_revision 6)`: below it the first such question ended
/// everything the ability still had to do.
#[test]
fn an_older_game_ends_the_resolution_there() {
    for (ability, who) in [(MODES, me()), (NUMBERS, me()), (NUMBER, me())] {
        let mut engine = table::<3>(5, me());
        tool(&mut engine, who, ability);
        if ability == MODES {
            asked(&mut engine, me());
            say(&mut engine, me(), PlayerAction::ChooseMode(0));
        } else if ability == NUMBERS {
            asked(&mut engine, me());
            say(&mut engine, me(), PlayerAction::ChooseNumber(3));
        }
        asked(&mut engine, them());
        leaves(&mut engine, them());
        assert_eq!(lives(&mut engine, &[0, 2]), [20, 20], "{ability}");
    }
}

/// Secret numbers, life bid in rounds, and mana for each player.
#[test]
fn what_each_player_does_goes_on_with_the_next() {
    let mut engine = table::<3>(NOW, me());
    tool(&mut engine, me(), NUMBERS);
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChooseNumber(3));
    asked(&mut engine, them());
    leaves(&mut engine, them());
    asked(&mut engine, seat(2));
    say(&mut engine, seat(2), PlayerAction::ChooseNumber(5));
    assert_eq!(lives(&mut engine, &[0, 2]), [24, 26]);

    let mut engine = table::<3>(NOW, me());
    tool(&mut engine, me(), BID);
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChooseNumber(2));
    asked(&mut engine, them());
    leaves(&mut engine, them());
    for who in [seat(2), me(), seat(2)] {
        asked(&mut engine, who);
        say(&mut engine, who, PlayerAction::ChooseNumber(0));
    }
    assert_eq!(lives(&mut engine, &[0, 2]), [19, 21]);

    let mut engine = table::<3>(NOW, me());
    tool(&mut engine, me(), EACH_MANA);
    asked(&mut engine, me());
    say(
        &mut engine,
        me(),
        PlayerAction::ChooseColor(ManaColor::Green),
    );
    asked(&mut engine, them());
    leaves(&mut engine, them());
    asked(&mut engine, seat(2));
    say(
        &mut engine,
        seat(2),
        PlayerAction::ChooseColor(ManaColor::Red),
    );
    let pool = |s: usize, c| engine.state().players[s].mana_pool.unspent(Some(c));
    assert_eq!(pool(0, ManaColor::Green), 1);
    assert_eq!(pool(2, ManaColor::Red), 1);
    assert_eq!(lives(&mut engine, &[0, 2]), [21, 21]);
}

/// "An opponent chooses a number": another opponent does, whom I name where
/// there are several.
#[test]
fn another_opponent_chooses_the_number() {
    let mut engine = table::<3>(NOW, me());
    tool(&mut engine, me(), NUMBER);
    asked(&mut engine, them());
    leaves(&mut engine, them());
    asked(&mut engine, seat(2));
    say(&mut engine, seat(2), PlayerAction::ChooseNumber(7));
    assert_eq!(lives(&mut engine, &[0, 2]), [28, 21]);

    let mut engine = table::<4>(NOW, me());
    tool(&mut engine, me(), NUMBER);
    asked(&mut engine, them());
    leaves(&mut engine, them());
    let Pending::ChoosePlayer { options, .. } = asked(&mut engine, me()) else {
        panic!("I name who chooses");
    };
    assert_eq!(options, [seat(2), seat(3)]);
    say(&mut engine, me(), PlayerAction::ChoosePlayer(seat(3)));
    let Pending::ChooseNumber { min, max, .. } = asked(&mut engine, seat(3)) else {
        panic!("the same question");
    };
    assert_eq!((min, max), (1, 9));
    // The second one leaves as well.
    leaves(&mut engine, seat(3));
    asked(&mut engine, seat(2));
    say(&mut engine, seat(2), PlayerAction::ChooseNumber(4));
    assert_eq!(lives(&mut engine, &[0, 2]), [25, 21]);

    // One I could name leaves, and then I do: nobody is left to say who.
    let mut engine = table::<4>(NOW, me());
    tool(&mut engine, me(), NUMBER);
    asked(&mut engine, them());
    leaves(&mut engine, them());
    asked(&mut engine, me());
    leaves(&mut engine, me());
    assert_eq!(lives(&mut engine, &[2, 3]), [21, 21]);
}

/// What a leaver would have paid is asked of nobody, and I am not asked who
/// should say it either.
#[test]
fn nobody_says_how_much_a_leaver_pays() {
    let mut engine = table::<4>(NOW, me());
    tool(&mut engine, me(), PRICE);
    asked(&mut engine, them());
    leaves(&mut engine, them());
    assert_eq!(lives(&mut engine, &[0, 2, 3]), [21, 21, 21]);
}

/// Who guesses in a leaver's place is the one who guessed.
#[test]
fn a_guess_is_the_stand_ins() {
    let mut engine = table::<3>(NOW, me());
    tool(&mut engine, me(), GUESS);
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChoosePlayer(them()));
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChooseMode(1));
    asked(&mut engine, them());
    leaves(&mut engine, them());
    asked(&mut engine, seat(2));
    say(&mut engine, seat(2), PlayerAction::ChooseNumber(4));
    assert_eq!(lives(&mut engine, &[0, 2]), [21, 31]);
}

/// An opponent separates my creatures and another chooses a pile.
#[test]
fn another_opponent_separates_the_piles() {
    let mut engine = table::<3>(NOW, me());
    let [first, second] = bears(&engine, me())[..] else {
        panic!("two Bears");
    };
    tool(&mut engine, me(), PILES);
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChoosePlayer(them()));
    asked(&mut engine, them());
    leaves(&mut engine, them());
    let Pending::ChooseCards {
        options, prompt, ..
    } = asked(&mut engine, seat(2))
    else {
        panic!("the piles are still separated");
    };
    assert_eq!((options.len(), prompt), (2, ChoicePrompt::FirstPile));
    say(
        &mut engine,
        seat(2),
        PlayerAction::ChooseObjects {
            objects: vec![first],
        },
    );
    assert!(matches!(
        asked(&mut engine, seat(2)),
        Pending::ChoosePile { .. }
    ));
    say(&mut engine, seat(2), PlayerAction::ChooseMode(0));
    assert_eq!(lives(&mut engine, &[0, 2]), [21, 21]);
    assert_eq!(bears(&engine, me()), [second]);

    // The same of the one who chooses between the piles.
    let mut engine = table::<4>(NOW, me());
    tool(&mut engine, me(), PILES);
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChoosePlayer(them()));
    asked(&mut engine, them());
    say(
        &mut engine,
        them(),
        PlayerAction::ChooseObjects { objects: vec![] },
    );
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChoosePlayer(seat(2)));
    asked(&mut engine, seat(2));
    leaves(&mut engine, seat(2));
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChoosePlayer(seat(3)));
    let Pending::ChoosePile { piles, .. } = asked(&mut engine, seat(3)) else {
        panic!("the same piles");
    };
    assert_eq!(piles.iter().map(Vec::len).collect::<Vec<_>>(), [0, 2]);
    say(&mut engine, seat(3), PlayerAction::ChooseMode(1));
    assert_eq!(lives(&mut engine, &[0, 1, 3]), [21, 21, 21]);
    assert!(bears(&engine, me()).is_empty());
}

/// Four revealed cards, separated by an opponent; and the player whose cards
/// they are leaves at the choice between the piles.
#[test]
fn revealed_cards_are_separated_by_another_opponent() {
    let mut engine = table::<3>(NOW, me());
    let hand = engine.state().zones.list(ZoneLocation::Hand(me())).len();
    tool(&mut engine, me(), REVEAL);
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChoosePlayer(them()));
    asked(&mut engine, them());
    leaves(&mut engine, them());
    let Pending::ChooseCards { options, .. } = asked(&mut engine, seat(2)) else {
        panic!("the cards are still separated");
    };
    say(
        &mut engine,
        seat(2),
        PlayerAction::ChooseObjects {
            objects: options[..3].to_vec(),
        },
    );
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChooseMode(0));
    assert_eq!(lives(&mut engine, &[0, 2]), [21, 21]);
    let now = engine.state().zones.list(ZoneLocation::Hand(me())).len();
    assert_eq!(now, hand + 3);

    let mut engine = table::<3>(NOW, me());
    tool(&mut engine, me(), REVEAL);
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChoosePlayer(them()));
    asked(&mut engine, them());
    say(
        &mut engine,
        them(),
        PlayerAction::ChooseObjects { objects: vec![] },
    );
    asked(&mut engine, me());
    leaves(&mut engine, me());
    assert_eq!(lives(&mut engine, &[1, 2]), [21, 21]);
}

/// "An opponent chooses a creature you control. You sacrifice it."
#[test]
fn another_opponent_chooses_the_sacrifice() {
    let mut engine = table::<3>(NOW, me());
    let kept = bears(&engine, me())[0];
    tool(&mut engine, me(), GIVE_UP);
    asked(&mut engine, me());
    say(&mut engine, me(), PlayerAction::ChoosePlayer(them()));
    asked(&mut engine, them());
    leaves(&mut engine, them());
    let Pending::ChooseCards { options, .. } = asked(&mut engine, seat(2)) else {
        panic!("a creature is still chosen");
    };
    say(
        &mut engine,
        seat(2),
        PlayerAction::ChooseObjects {
            objects: vec![*options.iter().find(|id| **id != kept).unwrap()],
        },
    );
    assert_eq!(lives(&mut engine, &[0, 2]), [21, 21]);
    assert_eq!(bears(&engine, me()), [kept]);
}

/// The leaver is no longer one of the players to choose from.
#[test]
fn another_opponent_chooses_a_player_who_is_there() {
    let mut engine = table::<3>(NOW, me());
    tool(&mut engine, me(), PLAYER);
    asked(&mut engine, them());
    leaves(&mut engine, them());
    let Pending::ChoosePlayer { options, .. } = asked(&mut engine, seat(2)) else {
        panic!("a player is still chosen");
    };
    assert_eq!(options, [me(), seat(2)]);
    say(&mut engine, seat(2), PlayerAction::ChoosePlayer(seat(2)));
    assert_eq!(lives(&mut engine, &[0, 2]), [21, 31]);
}

/// A price is refused, so what it would have prevented happens.
#[test]
fn a_price_among_several_is_not_paid() {
    let mut engine = table::<3>(NOW, me());
    tool(&mut engine, me(), PAY_OR);
    asked(&mut engine, them());
    leaves(&mut engine, them());
    assert_eq!(lives(&mut engine, &[0, 2]), [31, 21]);
}

/// The player whose ability it is leaves at its choice: that instruction is
/// left undone, and the others get what it says afterwards.
#[test]
fn what_the_controller_leaves_undecided_is_not_done() {
    for ability in [ROTATE, COLOR, REVEAL, PILES, GIVE_UP] {
        let mut engine = table::<3>(NOW, them());
        tool(&mut engine, them(), ability);
        asked(&mut engine, them());
        leaves(&mut engine, them());
        assert_eq!(lives(&mut engine, &[0, 2]), [21, 21], "{ability}");
        for owner in [me(), seat(2)] {
            assert_eq!(bears(&engine, owner).len(), 2, "{ability}");
        }
    }
}
