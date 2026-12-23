//! `CostPart::ExileForSymbols`: "Exile any number of black cards from your
//! graveyard with five or more black mana symbols among their mana costs".

use super::*;
use crate::choice::ChoicePrompt;
use baylee_cards_dsl::{Filter, PlayCostMode, PlayCount, PlaySource, PlayerRel, cost};
use baylee_core::color::{Color, ColorSet};

const ALTAR: u32 = 99_840;
const TWO: u32 = 99_841;
const HYBRID: u32 = 99_842;
const PHYREXIAN: u32 = 99_843;
const GENERIC: u32 = 99_844;
const GREEN: u32 = 99_845;

static BLACK: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Black]));
static ALTARS: &[AbilityDef] = &[paid(
    cost!(ExileForSymbols {
        filter: &BLACK,
        color: Color::Black,
        least: 5
    }),
    &[
        Effect::Play {
            source: PlaySource::ExiledForCost,
            filter: &Filter::Any,
            controller: PlayerRel::You,
            count: PlayCount::UpTo(1),
            cost: PlayCostMode::WithoutPayingManaCost,
            cast_only: true,
            copy: true,
            exile_instead_of_graveyard: false,
            optional: true,
        },
        Effect::gain_life(1),
    ],
    None,
)];

/// The Altar in play and `hand` in my graveyard, in that order.
fn altar(hand: &[u32]) -> (Bench, ObjectId, Vec<ObjectId>) {
    let none = KeywordSet::EMPTY;
    let bear = |index, name, cost| card(index, creature_face(name, cost, 2, 2), none, &[]);
    let mut engine = bench(
        771,
        vec![
            card(ALTAR, face("Altar", "{0}", TypeSet::ARTIFACT), none, ALTARS),
            bear(TWO, "Two", "{B}{B}"),
            bear(HYBRID, "Hybrid", "{B/G}{2/B}"),
            bear(PHYREXIAN, "Phyrexian", "{B/P}"),
            bear(GENERIC, "Generic", "{7}{B}"),
            bear(GREEN, "Green", "{G}{G}{G}{G}{G}"),
        ],
        [Seat::with(&[ALTAR]).holding(hand), Seat::default()],
    );
    to_main(&mut engine, me());
    let mut cards = Vec::new();
    for &index in hand {
        let id = objects(&engine, ZoneLocation::Hand(me()), index)[0];
        move_to_graveyard(&mut engine, me(), id);
        cards.push(id);
    }
    engine.refresh_offer();
    let altar = the(&engine, ZoneLocation::Battlefield, ALTAR);
    (engine, altar, cards)
}

/// What is asked: the cards offered, the fewest and the most of them.
fn asked(engine: &Bench) -> (Vec<ObjectId>, u8, u8) {
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt: ChoicePrompt::CostExile,
        total: None,
    } = engine.pending().clone()
    else {
        panic!("the price was expected, got {:?}", engine.pending());
    };
    assert_eq!(player, me());
    (options, min, max)
}

fn give(engine: &mut Bench, cards: &[ObjectId]) {
    let objects = cards.to_vec();
    engine
        .apply(me(), PlayerAction::ChooseObjects { objects })
        .expect("the cards were offered");
}

fn exiled(engine: &Bench, cards: &[ObjectId]) -> usize {
    cards
        .iter()
        .filter(|id| {
            engine
                .state()
                .object(**id)
                .is_some_and(|o| o.zone == crate::zone::Zone::Exile)
        })
        .count()
}

/// A hybrid and a Phyrexian symbol of the color are symbols of it (CR 107.4e,
/// 107.4f), generic mana is none, and five are needed.
#[test]
fn every_symbol_of_the_color_counts() {
    let offers = |hand: &[u32]| {
        let (engine, altar, _) = altar(hand);
        offer(&engine).1.abilities.contains(&(altar, 0))
    };
    assert!(offers(&[TWO, HYBRID, PHYREXIAN]), "two, two and one");
    assert!(!offers(&[TWO, HYBRID, GREEN]), "four, and a green card");
    assert!(!offers(&[TWO, PHYREXIAN, GENERIC]), "four of nine mana");
}

/// The question asks for the fewest cards that can do. A short answer is kept
/// and the rest asked for; nothing is exiled before it is enough.
#[test]
fn a_short_answer_is_completed() {
    let (mut engine, altar, cards) = altar(&[TWO, HYBRID, PHYREXIAN, GENERIC, GREEN]);
    activate(&mut engine, me(), altar, 0);
    let (options, min, max) = asked(&engine);
    assert_eq!((options.len(), min, max), (4, 3, 4), "the green one is not");
    let context = engine.decision_context();
    assert_eq!(
        (context.source, context.ability_index),
        (Some(altar), Some(0))
    );

    give(&mut engine, &[cards[0], cards[2], cards[3]]);
    assert_eq!(exiled(&engine, &cards), 0, "four symbols pay for nothing");
    assert_eq!(asked(&engine), (vec![cards[1]], 1, 1));
    give(&mut engine, &[cards[1]]);
    assert_eq!(exiled(&engine, &cards), 4);
}

/// More than enough is taken as it is, and what comes after is about the
/// cards exiled for this activation alone.
#[test]
fn more_is_allowed_and_only_these_are_copied() {
    let (mut engine, altar, cards) = altar(&[TWO, HYBRID, PHYREXIAN, GENERIC, TWO, TWO, TWO]);
    activate(&mut engine, me(), altar, 0);
    give(&mut engine, &cards[..4]);
    assert_eq!(exiled(&engine, &cards), 4);
    let copied = |engine: &mut Bench| {
        walk_until(engine, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
            unreachable!()
        };
        give(engine, &[]);
        settle(engine, me());
        options
    };
    let mut first = copied(&mut engine);
    first.sort_unstable();
    let mut paid = cards[..4].to_vec();
    paid.sort_unstable();
    assert_eq!(first, paid);

    activate(&mut engine, me(), altar, 0);
    give(&mut engine, &cards[4..]);
    assert_eq!(copied(&mut engine).len(), 3, "the four from before are not");
    assert_eq!(life(&engine, me()), 22);
}
