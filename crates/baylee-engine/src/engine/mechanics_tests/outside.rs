//! `Effect::WishFromOutside`: a card from outside the game and from nowhere
//! else.

use super::wave17a_panharmonicon_wascast_learn::bench_with_sideboard;
use super::*;
use crate::choice::ChoicePrompt;
use baylee_cards_dsl::{
    Amount, ChooseMove, ChooseZone, Condition, Filter, PlayerRel, TargetReq, TargetSpec,
};
use baylee_core::preset::FormatId;

const DRIVER: u32 = 99_796;
const BEAR: u32 = 99_797;
const ROCK: u32 = 99_798;

const PERMANENT: TargetSpec = TargetSpec::Object(&Filter::Another);
const CREATURE: &Filter = &Filter::CREATURE;

const EXILE: u32 = 0;
const SHOWN: u32 = 1;
const MUST: u32 = 2;
const TWO: u32 = 3;
static DRIVE: &[AbilityDef] = &[
    free(
        &[Effect::Exile { target: PERMANENT }],
        Some(TargetReq::exactly(PERMANENT, 1)),
    ),
    // "You may reveal a creature card you own from outside the game and put
    // it into your hand."
    free(
        &[Effect::WishFromOutside {
            filter: CREATURE,
            may: true,
            reveal: true,
        }],
        None,
    ),
    // "Put a creature card you own from outside the game into your hand."
    free(
        &[Effect::WishFromOutside {
            filter: CREATURE,
            may: false,
            reveal: false,
        }],
        None,
    ),
    // "You may reveal exactly two cards you own with different names from
    // outside the game. An opponent chooses one of them. You put that card
    // into your hand."
    free(
        &[Effect::CaptureAffected {
            first: &[Effect::RevealTwoFromOutside {
                filter: &Filter::Any,
            }],
            then: &[Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::RememberedCount, 1),
                then: &[
                    Effect::ChoosePlayerFrom {
                        among: PlayerRel::EachOpponent,
                    },
                    Effect::ChooseCard {
                        chooser: PlayerRel::Chosen,
                        zone: ChooseZone::Remembered,
                        filter: &Filter::Any,
                        min: 1,
                        max: Amount::Fixed(1),
                        movement: ChooseMove::Hand,
                        then: &[],
                    },
                ],
                otherwise: &[],
            }],
        }],
        None,
    ),
];

fn table(seed: u64, format: FormatId, outside: &[u32]) -> Bench {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let cards = vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        plain(ROCK, face("Rock", "{0}", TypeSet::ARTIFACT), &[]),
    ];
    let mut engine = bench_with_sideboard(
        seed,
        format,
        cards,
        [
            (Seat::with(&[DRIVER, BEAR]), outside.to_vec(), vec![]),
            (Seat::default(), vec![BEAR], vec![]),
        ],
    );
    to_main(&mut engine, me());
    let driver = the(&engine, ZoneLocation::Battlefield, DRIVER);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    activate(&mut engine, me(), driver, EXILE);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .expect("the bear is a target");
    settle(&mut engine, me());
    assert_eq!(
        engine.state().object(bear).map(|bear| bear.zone),
        Some(crate::zone::Zone::Exile)
    );
    engine
}

/// Activates a wish and gives the question it asks, if it asks one.
fn wish(engine: &mut Bench, ability: u32) -> Option<(Vec<ObjectId>, u8, u8)> {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, me(), driver, ability);
    for player in [me(), them()] {
        if matches!(engine.pending(), Pending::Priority { .. }) {
            engine
                .apply(player, PlayerAction::PassPriority)
                .expect("priority is passed");
        }
    }
    match engine.pending().clone() {
        Pending::ChooseCards {
            player,
            options,
            min,
            max,
            prompt: ChoicePrompt::Wish,
            ..
        } => {
            assert_eq!(player, me());
            Some((options, min, max))
        }
        _ => None,
    }
}

fn revealed(engine: &Bench, card: ObjectId) -> bool {
    engine.state().journal.entries().iter().any(
        |event| matches!(&event.event, crate::event::GameEvent::Revealed { cards, .. } if cards.contains(&card)),
    )
}

/// The creature card outside the game is offered: not the other card there,
/// not the one in exile, not the opponent's.
#[test]
fn a_wish_takes_what_is_outside_the_game() {
    let mut engine = table(801, FormatId::Freeform, &[BEAR, ROCK]);
    let bear = the(&engine, ZoneLocation::OutsideGame(me()), BEAR);
    assert_eq!(wish(&mut engine, SHOWN), Some((vec![bear], 0, 1)));
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![bear],
            },
        )
        .expect("the bear is taken");
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Hand(me()))
            .contains(&bear)
    );
    assert!(revealed(&engine, bear));
}

/// "You may": the card stays outside, and nobody has seen it.
#[test]
fn a_wish_may_be_left() {
    let mut engine = table(802, FormatId::Freeform, &[BEAR]);
    let bear = the(&engine, ZoneLocation::OutsideGame(me()), BEAR);
    assert!(wish(&mut engine, SHOWN).is_some());
    engine
        .apply(me(), PlayerAction::ChooseObjects { objects: vec![] })
        .expect("nothing is taken");
    assert_eq!(the(&engine, ZoneLocation::OutsideGame(me()), BEAR), bear);
    assert!(!revealed(&engine, bear));
}

/// "Put a card … into your hand" leaves no choice and shows nothing.
#[test]
fn a_wish_without_a_may_takes_one_unseen() {
    let mut engine = table(803, FormatId::Freeform, &[BEAR]);
    let bear = the(&engine, ZoneLocation::OutsideGame(me()), BEAR);
    assert_eq!(wish(&mut engine, MUST), Some((vec![bear], 1, 1)));
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![bear],
            },
        )
        .expect("the bear is taken");
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Hand(me()))
            .contains(&bear)
    );
    assert!(!revealed(&engine, bear));
}

/// CR 903.11: a player of Commander brings nothing into the game, and a card
/// in exile is no replacement for it.
#[test]
fn commander_has_nothing_outside_the_game() {
    let mut engine = table(804, FormatId::Commander, &[BEAR]);
    assert_eq!(wish(&mut engine, SHOWN), None);
    assert!(matches!(engine.pending(), Pending::Priority { .. }));
}

/// Two bears and a rock: the second card has another name than the first,
/// both are shown, and the opponent picks the one that comes.
#[test]
fn an_opponent_picks_one_of_two() {
    let mut engine = table(805, FormatId::Freeform, &[BEAR, ROCK, BEAR]);
    let bears = objects(&engine, ZoneLocation::OutsideGame(me()), BEAR);
    let rock = the(&engine, ZoneLocation::OutsideGame(me()), ROCK);
    let all = [bears[0], rock, bears[1]];
    let (options, min, max) = wish(&mut engine, TWO).expect("a card is asked for");
    assert_eq!((min, max), (0, 1));
    assert!(options.len() == 3 && all.iter().all(|card| options.contains(card)));
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![bears[1]],
            },
        )
        .expect("a bear is the first");
    let Pending::ChooseCards {
        player,
        options,
        min,
        ..
    } = engine.pending().clone()
    else {
        panic!("the second card is asked for")
    };
    assert_eq!((player, options, min), (me(), vec![rock], 1));
    assert!(!revealed(&engine, bears[1]));
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![rock],
            },
        )
        .expect("the rock is the second");
    assert!(revealed(&engine, bears[1]) && revealed(&engine, rock));
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("the opponent is asked")
    };
    assert_eq!(player, them());
    assert!(options.len() == 2 && options.contains(&bears[1]) && options.contains(&rock));
    engine
        .apply(
            them(),
            PlayerAction::ChooseObjects {
                objects: vec![rock],
            },
        )
        .expect("the opponent picks the rock");
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Hand(me()))
            .contains(&rock)
    );
    assert_eq!(
        objects(&engine, ZoneLocation::OutsideGame(me()), BEAR).len(),
        2
    );
}

/// Two cards of one name are not two different ones: nothing is asked.
#[test]
fn two_cards_of_one_name_are_not_enough() {
    let mut engine = table(806, FormatId::Freeform, &[BEAR, BEAR]);
    assert_eq!(wish(&mut engine, TWO), None);
}
