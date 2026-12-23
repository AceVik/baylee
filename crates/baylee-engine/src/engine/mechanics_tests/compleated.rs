//! Compleated planeswalkers (`StaticRule::Compleated`, CR 702.150a).

use super::*;
use baylee_cards_dsl::prelude::static_ability;
use baylee_cards_dsl::{
    CounterKind, CounterReplaceOp, Filter, Modifier, ReplacementRule, StaticRule,
};
use baylee_core::mana::ManaColor;

const WALKER: u32 = 9941;
const PLAIN: u32 = 9942;
const DOUBLER: u32 = 9943;
const SCALES: u32 = 9944;
const HALVER: u32 = 9945;

static WALKER_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::Rule(StaticRule::Compleated)
)];
static DOUBLER_AB: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::DoubleCounterPlacement {
        object_filter: &Filter::ControlledByYou,
    },
)];
static HALVER_AB: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::ModifyCounterPlacement {
        object_filter: &Filter::Any,
        kind: None,
        placer: None,
        effect_only: false,
        op: CounterReplaceOp::HalveFloor,
    },
)];
static SCALES_AB: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::ModifyCounterPlacement {
        object_filter: &Filter::Any,
        kind: Some(CounterKind::Loyalty),
        placer: None,
        effect_only: false,
        op: CounterReplaceOp::Add(1),
    },
)];

fn cards() -> Vec<&'static CardDef> {
    let walker = |name| FaceDef {
        loyalty: Some(7),
        ..face(name, "{G/P}{G/P}", TypeSet::PLANESWALKER)
    };
    let helper = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    vec![
        card(WALKER, walker("Walker"), KeywordSet::EMPTY, WALKER_AB),
        card(PLAIN, walker("Plain Walker"), KeywordSet::EMPTY, &[]),
        helper(DOUBLER, "Doubler", DOUBLER_AB),
        helper(SCALES, "Scales", SCALES_AB),
        helper(HALVER, "Halver", HALVER_AB),
    ]
}

/// Casts `index` with `mana` of its two symbols paid with mana and the others
/// with life, and says the loyalty it entered with.
fn loyalty(index: u32, mana: u32, helpers: &[u32]) -> u16 {
    let mut engine = bench(
        9_941,
        cards(),
        [Seat::with(helpers).holding(&[index]), Seat::with(&[])],
    );
    to_main(&mut engine, me());
    let start = life(&engine, me());
    add_pool(&mut engine, me(), ManaColor::Green, mana);
    let id = the(&engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card: id })
        .expect("payable");
    let mut left = mana;
    while let Pending::YesNo { player, .. } = *engine.pending() {
        let with_life = left == 0;
        left = left.saturating_sub(1);
        engine
            .apply(player, PlayerAction::YesNo(with_life))
            .expect("the engine asked");
    }
    settle(&mut engine, me());
    let paid = 2 * (2 - i32::try_from(mana).unwrap());
    assert_eq!(life(&engine, me()), start - paid);
    let walker = the(&engine, ZoneLocation::Battlefield, index);
    engine
        .state()
        .object(walker)
        .unwrap()
        .counters
        .get(CounterKind::Loyalty)
}

/// Two fewer for each symbol paid with life, none for one paid with mana, and
/// nothing for a planeswalker without the ability.
#[test]
fn life_paid_for_the_symbols_costs_loyalty() {
    assert_eq!(loyalty(WALKER, 2, &[]), 7);
    assert_eq!(loyalty(WALKER, 1, &[]), 5);
    assert_eq!(loyalty(WALKER, 0, &[]), 3);
    assert_eq!(loyalty(PLAIN, 0, &[]), 7);
}

/// Beside other replacements the better order for its controller: after what
/// adds and doubles, before what halves (CR 616.1).
#[test]
fn it_applies_where_it_costs_least() {
    assert_eq!(loyalty(WALKER, 2, &[DOUBLER]), 14);
    assert_eq!(loyalty(WALKER, 0, &[DOUBLER]), 10);
    assert_eq!(loyalty(WALKER, 0, &[SCALES]), 4);
    assert_eq!(loyalty(WALKER, 1, &[HALVER]), 2);
}
