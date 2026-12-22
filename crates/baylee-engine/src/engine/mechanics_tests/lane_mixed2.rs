//! What the lane "mixed2" taught the engine, each sentence with the board on
//! which it must not hold beside the one on which it does.

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, Filter, TargetReq, TargetSpec, Trigger, ZoneSel, spell,
    triggered,
};
use baylee_core::generated::subtypes::land::ISLAND;

/// Casts the free spell `index` out of the starting hand.
#[track_caller]
fn cast(engine: &mut Bench, index: u32) -> ObjectId {
    let card = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("a free spell is cast");
    card
}

#[track_caller]
fn choose(engine: &mut Bench, target: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("a legal target");
}

fn plus_counters(engine: &Bench, id: ObjectId) -> u16 {
    engine
        .state()
        .object(id)
        .map_or(0, |object| object.counters.get(CounterKind::P1P1))
}

const SWEEP: u32 = 9700;
const LOW: u32 = 9701;
const EVEN: u32 = 9702;
const HIGH: u32 = 9703;
const ISLE: u32 = 9704;

/// "Return to their owners' hands all creatures with toughness less than or
/// equal to the number of Islands you control."
#[test]
fn a_sweep_is_bounded_by_the_number_of_islands_you_control() {
    static ISLANDS: Amount = Amount::CountOf {
        filter: &Filter::And(&[Filter::HasSubtype(ISLAND), Filter::ControlledByYou]),
        zone: ZoneSel::Battlefield,
    };
    static SMALL: Filter =
        Filter::And(&[Filter::CREATURE, Filter::ToughnessAtMostAmount(&ISLANDS)]);
    static ABILITIES: &[AbilityDef] = &[spell!(&[Effect::ReturnAllToHand {
        filter: &SMALL,
        opponents_only: false,
    }])];
    let island = FaceDef {
        subtypes: &[ISLAND],
        ..face("Wet Rock", "", TypeSet::LAND)
    };
    let cards = vec![
        card(
            SWEEP,
            face("Rising Water", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            ABILITIES,
        ),
        card(
            LOW,
            creature_face("Low", "{0}", 5, 1),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            EVEN,
            creature_face("Even", "{0}", 1, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        card(
            HIGH,
            creature_face("High", "{0}", 1, 3),
            KeywordSet::EMPTY,
            &[],
        ),
        card(ISLE, island, KeywordSet::EMPTY, &[]),
    ];
    // Two Islands of mine count; the one across the table does not.
    let mut engine = bench_now(
        9700,
        cards,
        [
            Seat::with(&[ISLE, ISLE, EVEN]).holding(&[SWEEP]),
            Seat::with(&[ISLE, LOW, HIGH]),
        ],
    );
    to_main(&mut engine, me());
    cast(&mut engine, SWEEP);
    settle(&mut engine, me());
    assert_eq!(objects(&engine, ZoneLocation::Hand(me()), EVEN).len(), 1);
    assert_eq!(objects(&engine, ZoneLocation::Hand(them()), LOW).len(), 1);
    the(&engine, ZoneLocation::Battlefield, HIGH);
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, ISLE).len(),
        3,
        "a land without a toughness is no creature with a small one"
    );
}

const LEADER: u32 = 9710;

/// "Target creature card in your graveyard with toughness less than this
/// creature's toughness": measured by the permanent, counters included.
#[test]
fn toughness_less_than_the_sources_own_follows_its_counters() {
    static LOWER: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::Another,
        Filter::Not(&Filter::ToughnessAtLeastAmount(&Amount::SourceToughness)),
    ]);
    static ABILITIES: &[AbilityDef] = &[free(
        &[Effect::destroy(TargetSpec::Object(&LOWER))],
        Some(TargetReq::one(TargetSpec::Object(&LOWER))),
    )];
    let cards = || {
        vec![
            card(
                LEADER,
                creature_face("Leader", "{0}", 1, 2),
                KeywordSet::EMPTY,
                ABILITIES,
            ),
            card(
                LOW,
                creature_face("Low", "{0}", 5, 1),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                EVEN,
                creature_face("Even", "{0}", 1, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ]
    };
    let mut engine = bench_now(
        9710,
        cards(),
        [Seat::with(&[LEADER]), Seat::with(&[LOW, EVEN])],
    );
    to_main(&mut engine, me());
    let leader = the(&engine, ZoneLocation::Battlefield, LEADER);
    let options = |engine: &mut Bench| {
        activate(engine, me(), leader, 0);
        let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
            panic!("no target asked for: {:?}", engine.pending());
        };
        options
    };
    let low = the(&engine, ZoneLocation::Battlefield, LOW);
    let even = the(&engine, ZoneLocation::Battlefield, EVEN);
    assert_eq!(
        options(&mut engine),
        [low],
        "an equal toughness is not less"
    );
    choose(&mut engine, low);
    settle(&mut engine, me());
    assert!(objects(&engine, ZoneLocation::Battlefield, LOW).is_empty());

    let state = engine.dev_state_mut(me()).expect("dev commands");
    let counters = &mut state.object_mut(leader).expect("the leader").counters;
    counters.set(CounterKind::P1P1, 1);
    state.invalidate_projections();
    state.refresh_characteristics();
    engine.refresh_offer();
    assert_eq!(options(&mut engine), [even]);
}

const HERO: u32 = 9720;
const STRONG: u32 = 9721;
const STURDY: u32 = 9722;
const SAME: u32 = 9723;
const GROW: u32 = 9724;
const REMOVE: u32 = 9725;

/// "Whenever another creature you control enters, if it has greater power or
/// toughness than this creature, put a +1/+1 counter on this creature": a
/// printed trigger with the comparison evolve makes (CR 702.100c), asked
/// twice (CR 603.4).
#[test]
fn a_bigger_creature_entering_is_compared_as_it_enters_and_as_the_ability_resolves() {
    static OTHER: Filter =
        Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);
    static HERO_ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::EntersBattlefield(&OTHER),
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
        condition = Some(Condition::EvolveFromEvent)
    )];
    static GROW_ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(3),
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    static REMOVE_ABILITIES: &[AbilityDef] = &[spell!(
        &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    let cards = || {
        vec![
            card(
                HERO,
                creature_face("Hero", "{0}", 2, 3),
                KeywordSet::EMPTY,
                HERO_ABILITIES,
            ),
            card(
                STRONG,
                creature_face("Strong", "{0}", 3, 1),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                STURDY,
                creature_face("Sturdy", "{0}", 0, 4),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                SAME,
                creature_face("Same", "{0}", 2, 3),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                GROW,
                face("Grow", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                GROW_ABILITIES,
            ),
            card(
                REMOVE,
                face("Remove", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                REMOVE_ABILITIES,
            ),
        ]
    };
    // What enters, what is cast in response and at which of the two, and the
    // counters the hero ends with.
    for (entering, response, counters) in [
        (STRONG, None, 1),
        (STURDY, None, 1),
        (SAME, None, 0),
        (STRONG, Some((GROW, HERO)), 3),
        (STRONG, Some((REMOVE, STRONG)), 1),
    ] {
        let mut engine = bench_now(
            9720,
            cards(),
            [
                Seat::with(&[HERO]).holding(&[entering, GROW, REMOVE]),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        let hero = the(&engine, ZoneLocation::Battlefield, HERO);
        let entrant = cast(&mut engine, entering);
        if let Some((spell, at)) = response {
            walk_until(&mut engine, |e| {
                e.state()
                    .object(entrant)
                    .is_some_and(|o| o.zone == Zone::Battlefield)
                    && !e.state().zones.stack_is_empty()
                    && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
            });
            cast(&mut engine, spell);
            choose(&mut engine, if at == HERO { hero } else { entrant });
        }
        settle(&mut engine, me());
        assert_eq!(
            plus_counters(&engine, hero),
            counters,
            "{entering} entering, answered with {response:?}"
        );
    }
}
