//! "The first spell you cast during each of your turns has assist. When you
//! cast that spell, if another player spent mana to cast it, you and that
//! player each draw a card" (CR 702.132a).

use super::*;
use crate::choice::{NumberPrompt, YesNoPrompt};
use baylee_cards_dsl::prelude::static_ability;
use baylee_cards_dsl::{
    Amount, Condition, Filter, Modifier, PlayerRel, Trigger, ZoneRef, spell, triggered,
};

const DRUID: u32 = 9880;
const BOON: u32 = 9881;

static FIRST: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::FirstMatchingSpellThisTurn(&Filter::ControlledByYou),
]);
static CHRONICLE: &[AbilityDef] = &[
    static_ability!(
        Filter::And(&[
            Filter::InZone(ZoneRef::Stack),
            Filter::ControlledByYou,
            Filter::FirstMatchingSpellThisTurn(&Filter::ControlledByYou),
        ]),
        Modifier::AddKeyword(KeywordSet::ASSIST),
        condition = Some(Condition::YourTurn)
    ),
    triggered!(
        Trigger::SpellCastWithHelp(&FIRST),
        &[
            Effect::draw(1),
            Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::EventPlayer,
            },
        ],
        condition = Some(Condition::YourTurn)
    ),
];

fn table(abilities: &'static [AbilityDef]) -> (Bench, PlayerId) {
    static GAIN: &[AbilityDef] = &[spell!(&[Effect::gain_life(1)])];
    let cards = vec![
        card(
            DRUID,
            creature_face("Druid", "{0}", 1, 2),
            KeywordSet::EMPTY,
            abilities,
        ),
        card(
            BOON,
            face("Boon", "{2}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            GAIN,
        ),
    ];
    let mut engine = bench_now(
        9880,
        cards,
        [
            Seat::with(&[DRUID]).holding(&[BOON, BOON, BOON]),
            Seat::default(),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    let helper = PlayerId::new(2);
    let state = engine.dev_state_mut(me()).expect("dev commands");
    for seat in [me(), helper] {
        state.players[usize::from(seat.get())]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Colorless, 5);
    }
    engine.refresh_offer();
    (engine, helper)
}

fn hands(engine: &Bench) -> [usize; 3] {
    [0, 1, 2].map(|seat| {
        let hand = ZoneLocation::Hand(PlayerId::new(seat));
        engine.state().zones.list(hand).len()
    })
}

/// Casts a Boon; whoever is asked to help pays `helps`. Whether anybody was.
fn cast(engine: &mut Bench, helper: PlayerId, helps: u32) -> bool {
    let boon = objects(engine, ZoneLocation::Hand(me()), BOON)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: boon })
        .expect("the spell can be paid for");
    let asked = matches!(
        engine.pending(),
        Pending::YesNo {
            prompt: YesNoPrompt::Assist,
            ..
        }
    );
    if asked {
        engine.apply(me(), PlayerAction::YesNo(true)).unwrap();
        engine
            .apply(me(), PlayerAction::ChoosePlayer(helper))
            .unwrap();
        assert!(matches!(engine.pending(), Pending::ChooseNumber {
            player, max: 2, reason: NumberPrompt::Assist, ..
        } if *player == helper));
        engine
            .apply(helper, PlayerAction::ChooseNumber(helps))
            .unwrap();
    }
    settle(engine, me());
    asked
}

#[test]
fn whoever_helps_to_pay_for_your_first_spell_draws_with_you() {
    let (mut engine, helper) = table(CHRONICLE);
    let start = hands(&engine);
    assert!(cast(&mut engine, helper, 1), "the first spell has assist");
    // One card cast, one drawn; the third seat draws, the second does not.
    assert_eq!(hands(&engine), [start[0], start[1], start[2] + 1]);
    let after = hands(&engine);
    assert!(!cast(&mut engine, helper, 1), "the second spell has not");
    assert_eq!(hands(&engine), [after[0] - 1, after[1], after[2]]);
}

#[test]
fn nobody_draws_when_the_helper_spends_nothing() {
    let (mut engine, helper) = table(CHRONICLE);
    let start = hands(&engine);
    assert!(cast(&mut engine, helper, 0));
    assert_eq!(hands(&engine), [start[0] - 1, start[1], start[2]]);
}

/// Who helped is state only in a game with a card that asks.
#[test]
fn a_game_without_the_question_keeps_no_helper() {
    let (engine, _) = table(CHRONICLE);
    assert!(engine.state().per_turn.track_helpers.0);
    let (engine, _) = table(&[]);
    assert!(!engine.state().per_turn.track_helpers.0);
}
