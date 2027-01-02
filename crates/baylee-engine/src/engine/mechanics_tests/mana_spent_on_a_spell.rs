//! `Filter::ManaSpentToCast` and `Filter::ManaSpentBelowItsManaValue`: how
//! much mana paid for the spell a trigger sees (CR 601.2h, 603.4).

use super::*;
use baylee_cards_dsl::{Amount, AmountCmp, FaceRare, Filter, ManaCost, Trigger, triggered};
use baylee_core::mana::ManaColor;

/// A 2/2 that counts in life what it sees: 1 for four or more mana, 10 for no
/// mana, 100 for less than the mana value, 1000 for more than its own power.
const TELLER: u32 = 9790;
const FOUR: u32 = 9791;
const NOUGHT: u32 = 9792;
/// For {5}, or plotted for {1}.
const PLOTTED: u32 = 9793;
const FIREBALL: u32 = 9794;

static FOUR_OR_MORE: Filter = Filter::ManaSpentToCast(AmountCmp::AtLeast, &Amount::Fixed(4));
static NONE_AT_ALL: Filter = Filter::ManaSpentToCast(AmountCmp::Equal, &Amount::Fixed(0));
static MORE_THAN_ITS_POWER: Filter =
    Filter::ManaSpentToCast(AmountCmp::GreaterThan, &Amount::SourcePower);
static TELLS: &[AbilityDef] = &[
    triggered!(Trigger::SpellCast(&FOUR_OR_MORE), &[Effect::gain_life(1)]),
    triggered!(Trigger::SpellCast(&NONE_AT_ALL), &[Effect::gain_life(10)]),
    triggered!(
        Trigger::SpellCast(&Filter::ManaSpentBelowItsManaValue),
        &[Effect::gain_life(100)]
    ),
    triggered!(
        Trigger::SpellCast(&MORE_THAN_ITS_POWER),
        &[Effect::gain_life(1000)]
    ),
];

fn board(hand: u32) -> (Bench, ObjectId) {
    let of = |index, face| card(index, face, KeywordSet::EMPTY, &[]);
    let mut plotted = face("Plotted", "{5}", TypeSet::SORCERY);
    plotted.rare = rare(FaceRare {
        plot: Some(ManaCost::parse("{1}")),
        ..FaceRare::NONE
    });
    let mut engine = bench_now(
        3_532,
        vec![
            card(
                TELLER,
                creature_face("Teller", "{0}", 2, 2),
                KeywordSet::EMPTY,
                TELLS,
            ),
            of(FOUR, face("Four", "{4}", TypeSet::ARTIFACT)),
            of(NOUGHT, face("Nought", "{0}", TypeSet::ARTIFACT)),
            of(PLOTTED, plotted),
            of(FIREBALL, face("Fireball", "{X}{1}", TypeSet::ARTIFACT)),
        ],
        [Seat::with(&[TELLER]).holding(&[hand]), Seat::default()],
    );
    to_main(&mut engine, me());
    let card = the(&engine, ZoneLocation::Hand(me()), hand);
    (engine, card)
}

/// What the teller told of the spell cast with `mana` floating.
fn told(engine: &mut Bench, card: ObjectId, mana: u32, x: Option<u32>) -> i32 {
    let before = life(engine, me());
    if mana > 0 {
        add_pool(engine, me(), ManaColor::Colorless, mana);
    }
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    if let Some(x) = x {
        engine
            .apply(me(), PlayerAction::ChooseNumber(x))
            .expect("X is asked for");
    }
    settle(engine, me());
    life(engine, me()) - before
}

#[test]
fn a_trigger_sees_how_much_mana_was_spent() {
    let (mut engine, card) = board(FOUR);
    assert_eq!(told(&mut engine, card, 4, None), 1_001);
    let (mut engine, card) = board(NOUGHT);
    assert_eq!(told(&mut engine, card, 0, None), 10);
}

/// X is part of the mana value of a spell (CR 202.3e), so a paid X is not
/// "less than".
#[test]
fn an_x_that_was_paid_is_in_the_mana_value() {
    let (mut engine, card) = board(FIREBALL);
    assert_eq!(told(&mut engine, card, 3, Some(2)), 1_000);
    let (mut engine, card) = board(FIREBALL);
    assert_eq!(told(&mut engine, card, 1, Some(0)), 0);
}

/// A spell cast without paying had no mana, and keeps its mana value
/// (CR 202.3).
#[test]
fn a_spell_nobody_paid_for_had_no_mana() {
    let (mut engine, card) = board(PLOTTED);
    add_pool(&mut engine, me(), ManaColor::Colorless, 1);
    engine
        .apply(
            me(),
            PlayerAction::ActivateAbility {
                source: card,
                ability_index: crate::choice::PLOT_CARD,
            },
        )
        .expect("plotted");
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    assert_eq!(told(&mut engine, card, 0, None), 110);
}
