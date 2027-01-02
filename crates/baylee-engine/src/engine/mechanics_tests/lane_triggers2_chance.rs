//! What a player leaves to chance (`KeywordAction::LeaveToChance`): cards
//! discarded at random, coins flipped and dice rolled, against made-up cards.
use super::lane_triggers2_events::finish;
use super::*;
use baylee_cards_dsl::{
    Amount, Filter, KeywordAction, PlayerRel, TargetSpec, Trigger, cost, spell, triggered,
};

const GAMBLER: u32 = 99_770;
const TABLE: u32 = 99_771;
const WHIM: u32 = 99_772;
const BLANK: u32 = 99_773;

/// "Whenever you leave something to chance, you gain 100 life."
static GAMBLES: &[AbilityDef] = &[triggered!(
    Trigger::Performs {
        action: KeywordAction::LeaveToChance,
        who: PlayerRel::You,
        filter: &Filter::Any
    },
    &[Effect::gain_life(100)]
)];

static WON: &[Effect] = &[Effect::gain_life(1)];
const fn flips(count: u32, stop_on_loss: bool) -> Effect {
    Effect::FlipCoins {
        count: Amount::Fixed(count),
        stop_on_loss,
        per_win: WON,
        if_won_all: &[],
    }
}
const fn rolls(count: u32) -> Effect {
    Effect::RollDice {
        count: Amount::Fixed(count),
        sides: 6,
        modifier: 0,
    }
}
const fn discards(who: PlayerRel, count: u32) -> Effect {
    Effect::DiscardRandom {
        who,
        count: Amount::Fixed(count),
    }
}

const ONE_COIN: u32 = 0;
const THREE_COINS: u32 = 1;
const COINS_TWICE: u32 = 2;
const UNTIL_LOST: u32 = 3;
const TWO_DICE: u32 = 4;
const NO_DICE: u32 = 5;
const TWO_CARDS: u32 = 6;
const RIVALS_CARD: u32 = 7;
const COST_OF_TWO: u32 = 8;
const CHOSEN_CARD: u32 = 9;
const ONE_CREATURE: u32 = 10;
const RANDOM_TARGET: u32 = 11;
static TABLES: &[AbilityDef] = &[
    free(
        &[Effect::FlipCoin {
            won: &[],
            lost: &[],
        }],
        None,
    ),
    free(&[flips(3, false)], None),
    free(&[flips(2, false), flips(2, false)], None),
    free(
        &[Effect::FlipUntilLose {
            max_flips: None,
            per_win: &[],
            after: &[],
        }],
        None,
    ),
    free(&[rolls(2)], None),
    free(&[rolls(0)], None),
    free(&[discards(PlayerRel::You, 2)], None),
    free(&[discards(PlayerRel::EachOpponent, 1)], None),
    paid(
        cost!(DiscardRandom, DiscardRandom),
        &[Effect::gain_life(0)],
        None,
    ),
    paid(cost!(Discard(&Filter::Any)), &[Effect::gain_life(0)], None),
    free(
        &[Effect::DiscardRandomMatching {
            who: PlayerRel::You,
            filter: &Filter::CREATURE,
            count: Amount::Fixed(1),
        }],
        None,
    ),
    free(
        &[Effect::gain_life(0)],
        Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 1).chosen_at_random()),
    ),
];

static NOTHING: &[AbilityDef] = &[spell!(&[Effect::gain_life(0)])];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(
            GAMBLER,
            face("Gambler", "{0}", TypeSet::ENCHANTMENT),
            GAMBLES,
        ),
        plain(TABLE, face("Table", "{0}", TypeSet::ARTIFACT), TABLES),
        plain(
            WHIM,
            FaceDef {
                mandatory_additional_costs: &[
                    baylee_cards_dsl::CostPart::DiscardRandom,
                    baylee_cards_dsl::CostPart::DiscardRandom,
                ],
                ..face("Whim", "{0}", TypeSet::SORCERY)
            },
            NOTHING,
        ),
        plain(BLANK, creature_face("Blank", "{9}", 1, 1), &[]),
    ]
}

fn board(seed: u64, hand: &[u32]) -> Bench {
    board_with(seed, hand, &[GAMBLER, TABLE])
}

fn board_with(seed: u64, hand: &[u32], field: &[u32]) -> Bench {
    let mut engine = bench(
        seed,
        cards(),
        [
            Seat::with(field).holding(hand),
            Seat::default().holding(&[BLANK, BLANK]),
        ],
    );
    to_main(&mut engine, me());
    // Only the cards the test gives are in the hand.
    let drawn: Vec<_> = engine
        .state()
        .zones
        .list(ZoneLocation::Hand(me()))
        .iter()
        .copied()
        .filter(|&id| {
            engine
                .state()
                .object(id)
                .and_then(|o| o.card)
                .is_none_or(|card| !hand.contains(&card.index.get()))
        })
        .collect();
    let state = engine.dev_state_mut(me()).expect("dev commands");
    for card in drawn {
        state
            .move_object(
                card,
                ZoneLocation::Library(me()),
                ZonePosition::Top,
                crate::event::Cause::DevCommand,
            )
            .expect("back into the library");
    }
    engine
}

/// How often the Gambler heard it, from the hundreds of life gained.
fn heard(engine: &mut Bench, ability: u32) -> i32 {
    let before = life(engine, me());
    let table = the(engine, ZoneLocation::Battlefield, TABLE);
    activate(engine, me(), table, ability);
    if let Pending::ChooseCards { options, .. } = engine.pending().clone() {
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                },
            )
            .expect("a card to discard");
    }
    finish(engine);
    (life(engine, me()) - before) / 100
}

/// "One or more coins", "one or more dice": once for each instruction, and
/// a coin flipped after another one is a time of its own.
#[test]
fn coins_and_dice_count_once_for_each_time() {
    for seed in 770..776 {
        let mut engine = board(seed, &[]);
        assert_eq!(heard(&mut engine, ONE_COIN), 1);
        assert_eq!(heard(&mut engine, THREE_COINS), 1);
        assert_eq!(heard(&mut engine, COINS_TWICE), 2);
        assert_eq!(heard(&mut engine, TWO_DICE), 1);
        assert_eq!(heard(&mut engine, NO_DICE), 0);
        let coins = |engine: &Bench| {
            engine
                .state()
                .journal
                .entries()
                .iter()
                .filter(|entry| matches!(entry.event, crate::event::GameEvent::CoinFlipped { .. }))
                .count()
        };
        let before = coins(&engine);
        let times = heard(&mut engine, UNTIL_LOST);
        assert_eq!(times, i32::try_from(coins(&engine) - before).expect("few"));
    }
}

/// Cards an effect or a cost has you discard at random: once however many,
/// never for cards you choose, for none, or for what somebody else discards.
#[test]
fn random_discards_count_once_and_only_yours() {
    for (ability, hand, times) in [
        (TWO_CARDS, &[BLANK, BLANK, BLANK][..], 1),
        (TWO_CARDS, &[BLANK], 1),
        (TWO_CARDS, &[], 0),
        (RIVALS_CARD, &[BLANK, BLANK], 0),
        (COST_OF_TWO, &[BLANK, BLANK], 1),
        (CHOSEN_CARD, &[BLANK, BLANK], 0),
        (ONE_CREATURE, &[BLANK, WHIM], 1),
        (ONE_CREATURE, &[WHIM], 0),
    ] {
        let mut engine = board(777, hand);
        assert_eq!(heard(&mut engine, ability), times, "{ability} {hand:?}");
    }
}

/// CR 601.2h: a spell's random discards are paid together.
#[test]
fn a_spell_discards_at_random_as_it_is_cast() {
    let mut engine = board(778, &[WHIM, BLANK, BLANK]);
    let before = life(&engine, me());
    let card = the(&engine, ZoneLocation::Hand(me()), WHIM);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("two other cards pay for it");
    finish(&mut engine);
    assert_eq!(life(&engine, me()) - before, 100);
}

/// "One or more targets": where there is none to draw, nothing was left to
/// chance.
#[test]
fn a_target_drawn_at_random_counts_when_there_is_one() {
    let mut engine = board(779, &[]);
    assert_eq!(heard(&mut engine, RANDOM_TARGET), 0);
    let mut engine = board_with(779, &[], &[GAMBLER, TABLE, BLANK]);
    assert_eq!(heard(&mut engine, RANDOM_TARGET), 1);
}
