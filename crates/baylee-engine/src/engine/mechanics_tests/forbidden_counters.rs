//! "Can't have counters put on it" makes a cost that puts one unpayable
//! (CR 118.3): on itself, on another, and a planeswalker's loyalty.

use super::*;
use baylee_cards_dsl::{
    Amount, CostPart, CounterKind, CounterReplaceOp, Filter, ReplacementRule, mana_ability,
};

const BAN: u32 = 99_750;
const WALL: u32 = 99_751;
const WALKER: u32 = 99_752;
const OTHER: u32 = 99_753;

/// "Creatures and planeswalkers can't have counters put on them."
static BANS: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::ModifyCounterPlacement {
        object_filter: &Filter::Or(&[Filter::CREATURE, Filter::PLANESWALKER]),
        kind: None,
        placer: None,
        effect_only: false,
        op: CounterReplaceOp::Sub(u16::MAX),
    },
)];
static WALLS: &[AbilityDef] = &[
    // Wall of Roots.
    mana_ability!(
        Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::PutCounterSelf {
                kind: CounterKind::M1M1,
                n: 1,
            }],
        },
        &[Effect::mana(baylee_core::mana::ManaColor::Green, 1)]
    ),
    paid(
        Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::PutCounterOnOther {
                filter: &Filter::YOUR_CREATURE,
                kind: CounterKind::M1M1,
                n: 1,
            }],
        },
        &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }],
        None,
    ),
];
static WALKERS: &[AbilityDef] = &[loyalty(1), loyalty(0), loyalty(-1)];

const fn loyalty(cost: i8) -> AbilityDef {
    AbilityDef::Loyalty {
        cost,
        effects: &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }],
        targets: None,
        second_targets: None,
        third_targets: None,
    }
}

/// The table, the Wall and the Walker with loyalty on it.
fn table(revision: u16, banned: bool) -> (Bench, ObjectId, ObjectId) {
    let mut walker = face("Walker", "{0}", TypeSet::PLANESWALKER);
    walker.loyalty = Some(3);
    let cards = vec![
        card(
            BAN,
            face("Ban", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            BANS,
        ),
        card(
            WALL,
            creature_face("Wall", "{0}", 0, 5),
            KeywordSet::EMPTY,
            WALLS,
        ),
        card(WALKER, walker, KeywordSet::EMPTY, WALKERS),
        card(
            OTHER,
            face("Other", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let first = if banned { BAN } else { OTHER };
    let mut engine = bench_at(
        revision,
        750,
        cards,
        [
            Seat::with(&[first, WALL]).holding(&[WALKER]),
            Seat::with(&[]),
        ],
    );
    to_main(&mut engine, me());
    let wall = the(&engine, ZoneLocation::Battlefield, WALL);
    let walker = the(&engine, ZoneLocation::Hand(me()), WALKER);
    // Its loyalty is written by hand: nothing puts it on where none can be.
    engine
        .state
        .move_object(
            walker,
            ZoneLocation::Battlefield,
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("the Walker enters");
    let object = engine.state.object_mut(walker).expect("in play");
    object.counters.add(CounterKind::Loyalty, 3);
    engine.refresh_offer();
    (engine, wall, walker)
}

/// Which of the abilities above are offered.
fn offered(revision: u16, banned: bool) -> [bool; 5] {
    let (engine, wall, walker) = table(revision, banned);
    let (_, legal) = offer(&engine);
    let ability = |id, index| legal.abilities.contains(&(id, index));
    [
        legal.mana_abilities.contains(&wall) || ability(wall, 0),
        ability(wall, 1),
        ability(walker, 0),
        ability(walker, 1),
        ability(walker, 2),
    ]
}

#[test]
fn a_cost_that_puts_a_counter_cannot_be_paid_where_none_can_be_put() {
    let now = baylee_core::preset::RULES_REVISION;
    assert_eq!(offered(now, false), [true; 5]);
    assert_eq!(offered(now, true), [false, false, false, true, true]);
    assert_eq!(offered(5, true), [true; 5]);
}

/// Activated for real: with a counter where it may go, refused where it may
/// not, and for nothing in an older game.
#[test]
fn the_cost_is_paid_with_the_counter_or_not_at_all() {
    let pay = |revision, banned| {
        let (mut engine, wall, _) = table(revision, banned);
        let action = PlayerAction::ActivateAbility {
            source: wall,
            ability_index: 1,
        };
        let taken = engine.apply(me(), action).is_ok();
        if let Pending::ChooseCards { options, .. } = engine.pending().clone() {
            engine
                .apply(me(), PlayerAction::ChooseObjects { objects: options })
                .expect("the only creature");
        }
        settle(&mut engine, me());
        let counters = &engine.state().object(wall).expect("the Wall").counters;
        (taken, counters.get(CounterKind::M1M1), life(&engine, me()))
    };
    let now = baylee_core::preset::RULES_REVISION;
    assert_eq!(pay(now, false), (true, 1, 21));
    assert_eq!(pay(now, true), (false, 0, 20));
    assert_eq!(pay(5, true), (true, 0, 21));
}
