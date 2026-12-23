//! "If a land is tapped for mana, it produces … instead" (CR 106.12b): about
//! all the mana the ability makes, each effect once, in the order the player
//! who makes the mana chooses.

use super::*;
use baylee_cards_dsl::{
    Amount, CostPart, Filter, ManaSource, Modifier, TappedProduction, effect::ManaDistribution,
    static_ability,
};
use baylee_core::mana::ManaColor;
use baylee_core::preset::RULES_REVISION;

const RULE: u32 = 99_770;
const OTHER_RULE: u32 = 99_771;
const FOREST: u32 = 99_772;
const TEMPLE: u32 = 99_773;
const GARDEN: u32 = 99_774;
const MIRROR: u32 = 99_775;
const ROCK: u32 = 99_776;
const GIANT: u32 = 99_777;

const fn made(source: ManaSource, amount: u32) -> Effect {
    Effect::AddMana {
        source,
        amount: Amount::Fixed(amount),
        distribution: ManaDistribution::OneColor,
        restriction: None,
    }
}

const fn taps_for(effects: &'static [Effect]) -> AbilityDef {
    AbilityDef::Activated {
        cost: Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::TapSelf],
        },
        effects,
        targets: None,
        second_targets: None,
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: true,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    }
}

static TWO_COLORLESS: &[AbilityDef] = &[taps_for(&[made(
    ManaSource::Fixed(ManaColor::Colorless),
    2,
)])];
static GREEN_AND_WHITE: &[AbilityDef] = &[taps_for(&[
    made(ManaSource::Fixed(ManaColor::Green), 1),
    made(ManaSource::Fixed(ManaColor::White), 1),
])];
static LIKE_YOUR_LANDS: &[AbilityDef] = &[taps_for(&[made(
    ManaSource::LandColor {
        filter: &Filter::LAND,
        mine: true,
        any_type: true,
    },
    1,
)])];

const fn instead(filter: &'static Filter, production: TappedProduction) -> AbilityDef {
    static_ability!(*filter, Modifier::TappedManaInstead(production))
}

/// "… it produces {B} instead of any other type and amount."
static ONE_BLACK: &[AbilityDef] = &[instead(
    &Filter::LAND,
    TappedProduction::One {
        color: ManaColor::Black,
        at_least: 1,
    },
)];
/// "If a land is tapped for two or more mana, it produces {C} instead …"
static ONE_OF_SEVERAL: &[AbilityDef] = &[instead(
    &Filter::LAND,
    TappedProduction::One {
        color: ManaColor::Colorless,
        at_least: 2,
    },
)];
static TWICE: &[AbilityDef] = &[instead(&Filter::Any, TappedProduction::Times(2))];
static RED: &[AbilityDef] = &[instead(
    &Filter::LAND,
    TappedProduction::Type(ManaColor::Red),
)];
static BLUE: &[AbilityDef] = &[instead(
    &Filter::LAND,
    TappedProduction::Type(ManaColor::Blue),
)];
static YOUR_CHOICE: &[AbilityDef] = &[instead(&Filter::LAND, TappedProduction::ColorOfChoice)];
/// The older words, one entry for each type they are about.
static WHITE_TO_GREEN_TO_RED: &[AbilityDef] = &[
    static_ability!(
        Filter::LAND,
        Modifier::ReplaceTappedMana {
            from: ManaColor::White,
            to: ManaColor::Green,
        }
    ),
    static_ability!(
        Filter::LAND,
        Modifier::ReplaceTappedMana {
            from: ManaColor::Green,
            to: ManaColor::Red,
        }
    ),
];

fn board(
    revision: u16,
    rule: &'static [AbilityDef],
    other_rule: &'static [AbilityDef],
    hand: &[u32],
) -> Bench {
    let none = KeywordSet::EMPTY;
    let land = |name| face(name, "", TypeSet::LAND);
    let mut forest = land("Forest");
    forest.subtypes = &[baylee_core::generated::subtypes::land::FOREST];
    let cards = vec![
        card(RULE, face("Rule", "{0}", TypeSet::ENCHANTMENT), none, rule),
        card(
            OTHER_RULE,
            face("Other Rule", "{0}", TypeSet::ENCHANTMENT),
            none,
            other_rule,
        ),
        card(FOREST, forest, none, &[]),
        card(TEMPLE, land("Temple"), none, TWO_COLORLESS),
        card(GARDEN, land("Garden"), none, GREEN_AND_WHITE),
        card(MIRROR, land("Mirror"), none, LIKE_YOUR_LANDS),
        card(
            ROCK,
            face("Rock", "{0}", TypeSet::ARTIFACT),
            none,
            TWO_COLORLESS,
        ),
        card(GIANT, creature_face("Giant", "{4}", 4, 4), none, &[]),
    ];
    let mine = Seat::with(&[RULE, OTHER_RULE, FOREST, TEMPLE, GARDEN, MIRROR, ROCK]).holding(hand);
    let mut engine = bench_at(revision, 770, cards, [mine, Seat::with(&[])]);
    to_main(&mut engine, me());
    engine
}

/// Taps a permanent for mana and answers a colour question with `color`.
/// White, blue, black, red, green, colorless in the pool after it, which is
/// emptied; and the colours that were asked about.
fn tap(engine: &mut Bench, index: u32, color: Option<ManaColor>) -> ([u32; 6], Vec<ManaColor>) {
    let source = the(engine, ZoneLocation::Battlefield, index);
    let action = if index == FOREST {
        PlayerAction::ActivateManaAbility { source }
    } else {
        PlayerAction::ActivateAbility {
            source,
            ability_index: 0,
        }
    };
    engine.apply(me(), action).expect("an untapped source");
    let mut asked = Vec::new();
    while let Pending::ChooseColor { options, .. } = &engine.pending {
        asked.clone_from(options);
        let color = color.unwrap_or(options[0]);
        engine
            .apply(me(), PlayerAction::ChooseColor(color))
            .expect("a colour it offered");
    }
    let pool = &mut engine.state.players[0].mana_pool;
    let mana = ManaColor::ALL.map(|color| pool.available(color));
    *pool = baylee_core::mana::ManaPool::default();
    engine.state.set_tapped(source, false);
    (mana, asked)
}

fn made_by(rule: &'static [AbilityDef], other_rule: &'static [AbilityDef], index: u32) -> [u32; 6] {
    let mut engine = board(RULES_REVISION, rule, other_rule, &[]);
    let (mana, asked) = tap(&mut engine, index, None);
    assert_eq!(asked, [], "nothing to choose");
    mana
}

#[test]
fn a_land_makes_one_black_and_nothing_else() {
    assert_eq!(made_by(ONE_BLACK, &[], FOREST), [0, 0, 1, 0, 0, 0]);
    assert_eq!(made_by(ONE_BLACK, &[], TEMPLE), [0, 0, 1, 0, 0, 0]);
    // Both types the one ability makes are one production.
    assert_eq!(made_by(ONE_BLACK, &[], GARDEN), [0, 0, 1, 0, 0, 0]);
    assert_eq!(made_by(ONE_BLACK, &[], ROCK), [0, 0, 0, 0, 0, 2], "no land");
}

#[test]
fn only_a_tap_for_two_or_more_is_cut_to_one() {
    assert_eq!(made_by(ONE_OF_SEVERAL, &[], FOREST), [0, 0, 0, 0, 1, 0]);
    assert_eq!(made_by(ONE_OF_SEVERAL, &[], TEMPLE), [0, 0, 0, 0, 0, 1]);
    assert_eq!(made_by(ONE_OF_SEVERAL, &[], GARDEN), [0, 0, 0, 0, 0, 1]);
}

#[test]
fn twice_as_much_and_twice_that() {
    assert_eq!(made_by(TWICE, &[], FOREST), [0, 0, 0, 0, 2, 0]);
    assert_eq!(made_by(TWICE, &[], GARDEN), [2, 0, 0, 0, 2, 0]);
    assert_eq!(made_by(TWICE, TWICE, ROCK), [0, 0, 0, 0, 0, 8]);
    // Twice first would leave one black, so it comes second.
    assert_eq!(made_by(ONE_BLACK, TWICE, TEMPLE), [0, 0, 2, 0, 0, 0]);
    assert_eq!(made_by(TWICE, ONE_BLACK, FOREST), [0, 0, 2, 0, 0, 0]);
    // One green is not two or more until it is twice as much.
    assert_eq!(made_by(ONE_OF_SEVERAL, TWICE, FOREST), [0, 0, 0, 0, 0, 1]);
}

/// Two effects that disagree about the type: the last one says, and the
/// player who taps the land says which that is.
#[test]
fn the_player_orders_two_types() {
    for index in [FOREST, GARDEN] {
        for color in [ManaColor::Blue, ManaColor::Red] {
            let mut engine = board(RULES_REVISION, RED, BLUE, &[]);
            let (mana, asked) = tap(&mut engine, index, Some(color));
            assert_eq!(asked, [ManaColor::Blue, ManaColor::Red]);
            let amount = if index == GARDEN { 2 } else { 1 };
            let mut expected = [0; 6];
            expected[color.index()] = amount;
            assert_eq!(mana, expected);
        }
    }
}

#[test]
fn a_color_of_your_choice() {
    for index in [FOREST, GARDEN] {
        let mut engine = board(RULES_REVISION, YOUR_CHOICE, &[], &[]);
        let (mana, asked) = tap(&mut engine, index, Some(ManaColor::White));
        assert_eq!(asked.len(), 5, "colorless is no color");
        assert_eq!(mana, [if index == GARDEN { 2 } else { 1 }, 0, 0, 0, 0, 0]);
    }
}

/// What a land could make is what comes of it (CR 106.7).
#[test]
fn a_land_that_mirrors_lands_sees_what_they_make() {
    let mut engine = board(RULES_REVISION, RED, BLUE, &[]);
    let (_, asked) = tap(&mut engine, MIRROR, None);
    assert_eq!(asked, [ManaColor::Blue, ManaColor::Red]);
    assert_eq!(made_by(ONE_BLACK, &[], MIRROR), [0, 0, 1, 0, 0, 0]);
}

/// Each effect applies once: what one sentence turned green is not turned
/// red by the same sentence. A game of before did just that.
#[test]
fn one_sentence_changes_a_type_once() {
    for (revision, expected) in [
        (RULES_REVISION, [0, 0, 0, 1, 1, 0]),
        (5, [0, 0, 0, 2, 0, 0]),
    ] {
        let mut engine = board(revision, WHITE_TO_GREEN_TO_RED, &[], &[]);
        assert_eq!(tap(&mut engine, GARDEN, None).0, expected);
    }
}

/// No cost is out of reach for what the lands' own words say.
#[test]
fn twice_the_mana_reaches_twice_the_cost() {
    for (rule, reached) in [(&[][..], false), (TWICE, true)] {
        let mut engine = board(RULES_REVISION, rule, &[], &[GIANT]);
        for index in [GARDEN, MIRROR, ROCK] {
            let source = the(&engine, ZoneLocation::Battlefield, index);
            engine.state.set_tapped(source, true);
        }
        let giant = the(&engine, ZoneLocation::Hand(me()), GIANT);
        let spend = crate::casting::SpendFor::Spell(giant);
        let cost = ManaCost::parse("{4}");
        assert_eq!(engine.reaches_cast_mana(me(), giant, spend, &cost), reached);
    }
}
