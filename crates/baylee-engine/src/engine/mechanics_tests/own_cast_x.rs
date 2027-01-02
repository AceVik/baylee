//! "When you cast this spell, … X": the X of a spell in its own cast trigger
//! is the one announced for the spell (CR 107.3i), whatever becomes of it.

use super::*;
use baylee_cards_dsl::prelude::triggered;
use baylee_cards_dsl::{Amount, CounterKind, EnterModifier, Filter, TargetSpec, Trigger};
use baylee_core::mana::ManaColor;

const JELLY: u32 = 99_740;
const SWARM: u32 = 99_741;
const WATCHER: u32 = 99_742;
const DENIAL: u32 = 99_743;
const BEAR: u32 = 99_744;

/// "When you cast this spell, you gain half X life, rounded down."
static JELLIES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::This),
    &[Effect::GainLife {
        amount: Amount::Half {
            base: &Amount::X,
            round_up: false,
        },
    }]
)];
/// "When you cast this spell, tap up to X target creatures."
static SWARMS: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::This),
    &[Effect::TapTarget],
    targets = Some(TargetReq::up_to_x(TargetSpec::Object(&Filter::CREATURE)))
)];
/// "Whenever you cast a spell, you may have the value of X become 9. Whenever
/// you cast a spell, you gain X life", which says no X of that spell.
static WATCHERS: &[AbilityDef] = &[
    triggered!(
        Trigger::SpellCast(&Filter::ControlledByYou),
        &[Effect::MayDo {
            effects: &[Effect::EventXBecomes {
                value: Amount::Fixed(9),
            }],
        }]
    ),
    triggered!(
        Trigger::SpellCast(&Filter::ControlledByYou),
        &[Effect::GainLife { amount: Amount::X }]
    ),
];
static DENIALS: &[AbilityDef] = &[free(
    &[Effect::CounterTargetSpell],
    Some(TargetReq::one(TargetSpec::Spell(&Filter::Any))),
)];

fn table(mine: &[u32]) -> Bench {
    let mut engine = bench_now(
        99_740,
        vec![
            card(
                JELLY,
                FaceDef {
                    enter_modifiers: &[EnterModifier::WithCounters {
                        kind: CounterKind::P1P1,
                        amount: Amount::X,
                    }],
                    ..creature_face("Jelly", "{X}", 1, 1)
                },
                KeywordSet::EMPTY,
                JELLIES,
            ),
            card(
                SWARM,
                face("Swarm", "{X}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                SWARMS,
            ),
            card(
                WATCHER,
                face("Watcher", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                WATCHERS,
            ),
            card(
                DENIAL,
                face("Denial", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                DENIALS,
            ),
            card(
                BEAR,
                creature_face("Bear", "{0}", 2, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ],
        [
            Seat::with(mine).holding(&[JELLY, SWARM]),
            Seat::with(&[BEAR, BEAR, BEAR]),
        ],
    );
    to_main(&mut engine, me());
    add_pool(&mut engine, me(), ManaColor::Green, 9);
    engine
}

fn cast(engine: &mut Bench, index: u32, x: u32) -> ObjectId {
    let card = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("mana floats");
    engine
        .apply(me(), PlayerAction::ChooseNumber(x))
        .expect("X is affordable");
    card
}

/// The trigger resolves before the spell, with its X halved and rounded down.
#[test]
fn the_trigger_reads_the_x_of_the_spell() {
    for (x, gained) in [(5, 2), (4, 2), (1, 0), (0, 0)] {
        let mut engine = table(&[]);
        let jelly = cast(&mut engine, JELLY, x);
        walk_until(&mut engine, |e| {
            e.state().zones.list(ZoneLocation::Stack).len() == 1
        });
        assert_eq!(life(&engine, me()), 20 + gained, "X is {x}");
        assert!(engine.state().zones.contains(jelly, ZoneLocation::Stack));
        settle(&mut engine, me());
        let counters = &engine.state().object(jelly).expect("entered").counters;
        assert_eq!(u32::from(counters.get(CounterKind::P1P1)), x);
    }
}

/// "Up to X target creatures": three may be chosen of three, one of one.
#[test]
fn as_many_targets_as_x() {
    for x in [1, 2] {
        let mut engine = table(&[]);
        cast(&mut engine, SWARM, x);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        let Pending::ChooseTargets { min, max, .. } = engine.pending() else {
            unreachable!()
        };
        assert_eq!((*min, *max), (0, x));
    }
}

/// Another ability that changes the X of the spell changes it here too, and
/// the X of an ability about other people's spells stays 0.
#[test]
fn a_changed_x_changes_both() {
    for (yes, gained) in [(true, 4), (false, 1)] {
        let mut engine = table(&[WATCHER]);
        engine.house_rules.order_triggers = true;
        let jelly = cast(&mut engine, JELLY, 3);
        // My three triggers go on the stack in the order I like: the offer
        // has to resolve before the trigger of the spell.
        let Pending::Arrange { mut cards, .. } = engine.pending().clone() else {
            panic!("three triggers to order: {:?}", engine.pending())
        };
        cards.reverse();
        engine
            .apply(me(), PlayerAction::Arrange { piles: vec![cards] })
            .expect("any order");
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
        });
        assert_eq!(life(&engine, me()), 20, "the offer comes first");
        engine.apply(me(), PlayerAction::YesNo(yes)).expect("may");
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20 + gained);
        let counters = &engine.state().object(jelly).expect("entered").counters;
        assert_eq!(counters.get(CounterKind::P1P1), if yes { 9 } else { 3 });
    }
}

/// The spell may be countered: the trigger still knows its X.
#[test]
fn a_countered_spell_leaves_the_trigger_its_x() {
    let mut engine = table(&[DENIAL]);
    let jelly = cast(&mut engine, JELLY, 6);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::Priority { .. })
            && e.state().zones.list(ZoneLocation::Stack).len() == 2
    });
    let denial = the(&engine, ZoneLocation::Battlefield, DENIAL);
    activate(&mut engine, me(), denial, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![jelly],
                players: vec![],
            },
        )
        .expect("the spell is a target");
    settle(&mut engine, me());
    assert!(
        engine
            .state()
            .zones
            .contains(jelly, ZoneLocation::Graveyard(me()))
    );
    assert_eq!(life(&engine, me()), 23);
}
