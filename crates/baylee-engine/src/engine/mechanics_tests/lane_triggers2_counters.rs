//! One or more counters put on one or more permanents
//! (`Trigger::CountersPutTogether`), against made-up cards.
use super::lane_triggers2_events::finish;
use super::*;
use baylee_cards_dsl::{Amount, CounterKind, Filter, PlayerRel, Trigger, loyalty, triggered};

const YOURS: u32 = 99_760;
const ANYONES: u32 = 99_761;
const TRAINER: u32 = 99_762;
const BEAR: u32 = 99_763;
const WALKER: u32 = 99_764;
const LOYAL: u32 = 99_765;

static OTHERS: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::Another]);
static WALKERS: Filter = Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou]);
/// Each time is worth a hundred life, and each of its counters one.
static TOLD: &[Effect] = &[
    Effect::gain_life(100),
    Effect::GainLife {
        amount: Amount::EventAmount,
    },
];
static HEARS_YOURS: &[AbilityDef] = &[triggered!(
    Trigger::CountersPutTogether {
        kind: CounterKind::P1P1,
        by: PlayerRel::You,
        filter: &OTHERS
    },
    TOLD
)];
static HEARS_ALL: &[AbilityDef] = &[triggered!(
    Trigger::CountersPutTogether {
        kind: CounterKind::P1P1,
        by: PlayerRel::EachPlayer,
        filter: &OTHERS
    },
    TOLD
)];
static HEARS_LOYALTY: &[AbilityDef] = &[triggered!(
    Trigger::CountersPutTogether {
        kind: CounterKind::Loyalty,
        by: PlayerRel::EachPlayer,
        filter: &WALKERS
    },
    TOLD
)];

const fn sweep(kind: CounterKind, filter: &'static Filter, n: u32) -> Effect {
    Effect::AddCounterFilter {
        filter,
        kind,
        amount: Amount::Fixed(n),
    }
}
const ALL: u32 = 0;
const ALL_TWICE: u32 = 1;
const OTHER_KIND: u32 = 2;
const ITSELF: u32 = 3;
const BOTH_KINDS: u32 = 4;
static TRAINS: &[AbilityDef] = &[
    free(&[sweep(CounterKind::P1P1, &Filter::CREATURE, 2)], None),
    free(
        &[
            sweep(CounterKind::P1P1, &Filter::CREATURE, 1),
            sweep(CounterKind::P1P1, &Filter::CREATURE, 1),
        ],
        None,
    ),
    free(&[sweep(CounterKind::Shield, &Filter::CREATURE, 1)], None),
    free(
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
        None,
    ),
    free(
        &[
            sweep(CounterKind::Shield, &Filter::CREATURE, 1),
            sweep(CounterKind::P1P1, &Filter::CREATURE, 1),
        ],
        None,
    ),
];

static PLUS: &[AbilityDef] = &[loyalty!(2, &[Effect::gain_life(0)])];

fn cards() -> Vec<&'static CardDef> {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    vec![
        plain(YOURS, creature_face("Yours", "{0}", 1, 1), HEARS_YOURS),
        plain(ANYONES, creature_face("Anyones", "{0}", 1, 1), HEARS_ALL),
        plain(TRAINER, creature_face("Trainer", "{0}", 1, 1), TRAINS),
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
        plain(
            WALKER,
            FaceDef {
                loyalty: Some(3),
                ..face("Walker", "{0}", TypeSet::PLANESWALKER)
            },
            PLUS,
        ),
        plain(
            LOYAL,
            face("Loyal", "{0}", TypeSet::ENCHANTMENT),
            HEARS_LOYALTY,
        ),
    ]
}

/// The life its controller gains once the ability has resolved.
fn told(engine: &mut Bench, source: u32, ability: u32) -> i32 {
    let before = life(engine, me());
    let source = the(engine, ZoneLocation::Battlefield, source);
    activate(engine, me(), source, ability);
    finish(engine);
    life(engine, me()) - before
}

/// One instruction is one time, whatever else it reaches: the Trainer and a
/// Bear are other creatures of yours, the hearer itself and the opponent's
/// Bear are not.
#[test]
fn counters_on_several_permanents_are_one_event() {
    for hearer in [YOURS, ANYONES] {
        let mut engine = bench(
            760,
            cards(),
            [Seat::with(&[hearer, TRAINER, BEAR]), Seat::with(&[BEAR])],
        );
        to_main(&mut engine, me());
        assert_eq!(told(&mut engine, TRAINER, ALL), 104);
        assert_eq!(told(&mut engine, TRAINER, ALL_TWICE), 204);
        assert_eq!(told(&mut engine, TRAINER, OTHER_KIND), 0);
        assert_eq!(told(&mut engine, TRAINER, BOTH_KINDS), 102);
        assert_eq!(told(&mut engine, TRAINER, ITSELF), 101);
    }
}

/// "You put" is who puts them, and "are put" is anybody.
#[test]
fn who_puts_the_counters_matters_only_where_it_is_said() {
    for (hearer, gained) in [(YOURS, 0), (ANYONES, 102)] {
        let mut engine = bench(
            761,
            cards(),
            [Seat::with(&[hearer, BEAR]), Seat::with(&[TRAINER])],
        );
        to_main(&mut engine, me());
        engine
            .apply(me(), PlayerAction::PassPriority)
            .expect("the opponent may act");
        let before = life(&engine, me());
        let trainer = the(&engine, ZoneLocation::Battlefield, TRAINER);
        activate(&mut engine, them(), trainer, ALL);
        walk_until(&mut engine, |e| {
            e.state().zones.stack_is_empty() && matches!(e.pending(), Pending::Priority { .. })
        });
        assert_eq!(life(&engine, me()) - before, gained, "{hearer}");
    }
}

/// The loyalty a planeswalker enters with is put on it (CR 122.6, 306.5b),
/// and so is what its own cost puts there (CR 606.4).
#[test]
fn a_planeswalker_gets_its_loyalty_counters_together() {
    let mut engine = bench(
        762,
        cards(),
        [Seat::with(&[LOYAL]).holding(&[WALKER]), Seat::default()],
    );
    to_main(&mut engine, me());
    let before = life(&engine, me());
    let card = the(&engine, ZoneLocation::Hand(me()), WALKER);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("a free planeswalker");
    finish(&mut engine);
    assert_eq!(life(&engine, me()) - before, 103);
    assert_eq!(told(&mut engine, WALKER, 0), 102);
}
