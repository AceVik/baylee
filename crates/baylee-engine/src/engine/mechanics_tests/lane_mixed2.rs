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

const TOY: u32 = 9730;
const MONK: u32 = 9731;
const ZAP: u32 = 9732;
const PROBE: u32 = 9733;
const RISER: u32 = 9734;

/// The objects the ability `index` of `probe` may be pointed at.
#[track_caller]
fn aims(engine: &mut Bench, probe: ObjectId, index: u32) -> Vec<ObjectId> {
    activate(engine, me(), probe, index);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("no target asked for: {:?}", engine.pending());
    };
    options
}

#[track_caller]
fn top(engine: &Bench) -> ObjectId {
    *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .last()
        .expect("something on the stack")
}

const fn copy_of(filter: &'static Filter) -> AbilityDef {
    free(
        &[Effect::CopyTargetAbility],
        Some(TargetReq::one(TargetSpec::AbilityOnStack(filter))),
    )
}

/// "Copy target activated or triggered ability you control from an artifact
/// source" and "copy target triggered ability you control": the source is
/// read as it last existed (CR 113.7a), and a keyword's triggered ability is
/// one although no printed line put it on the stack.
#[test]
fn an_ability_on_the_stack_is_chosen_by_its_source_and_by_its_kind() {
    static FROM_ARTIFACT: Filter = Filter::And(&[
        Filter::ControlledByYou,
        Filter::AbilityFrom(&Filter::ARTIFACT),
    ]);
    static TRIGGERED: Filter = Filter::And(&[
        Filter::ControlledByYou,
        Filter::TriggeredAbilityFrom(&Filter::Any),
    ]);
    static TRIGGERED_ARTIFACT: Filter = Filter::TriggeredAbilityFrom(&Filter::ARTIFACT);
    static TOY_ABILITIES: &[AbilityDef] = &[paid(
        baylee_cards_dsl::Cost {
            mana: baylee_core::mana::ManaCost::ZERO,
            parts: &[baylee_cards_dsl::CostPart::SacrificeSelf],
        },
        &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }],
        None,
    )];
    static ZAP_ABILITIES: &[AbilityDef] = &[spell!(&[Effect::GainLife {
        amount: Amount::Fixed(10),
    }])];
    static PROBE_ABILITIES: &[AbilityDef] = &[
        copy_of(&FROM_ARTIFACT),
        copy_of(&TRIGGERED),
        copy_of(&TRIGGERED_ARTIFACT),
    ];
    let cards = vec![
        card(
            TOY,
            face("Toy", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            TOY_ABILITIES,
        ),
        card(
            MONK,
            creature_face("Monk", "{0}", 1, 1),
            KeywordSet::PROWESS,
            &[],
        ),
        card(
            ZAP,
            face("Zap", "{0}", TypeSet::INSTANT),
            KeywordSet::EMPTY,
            ZAP_ABILITIES,
        ),
        card(
            PROBE,
            creature_face("Probe", "{0}", 1, 1),
            KeywordSet::EMPTY,
            PROBE_ABILITIES,
        ),
    ];
    let mut engine = bench_now(
        9730,
        cards,
        [
            Seat::with(&[TOY, MONK, PROBE]).holding(&[ZAP]),
            Seat::with(&[TOY]),
        ],
    );
    to_main(&mut engine, me());
    let probe = the(&engine, ZoneLocation::Battlefield, PROBE);
    let monk = the(&engine, ZoneLocation::Battlefield, MONK);
    let toy = objects(&engine, ZoneLocation::Battlefield, TOY)
        .into_iter()
        .find(|&id| engine.state().object(id).unwrap().controller == me())
        .expect("my toy");
    cast(&mut engine, ZAP);
    let prowess = top(&engine);
    activate(&mut engine, me(), toy, 0);
    let toy_ability = top(&engine);
    assert!(
        objects(&engine, ZoneLocation::Battlefield, TOY).len() == 1,
        "my toy was sacrificed for its ability"
    );
    assert_eq!(aims(&mut engine, probe, 0), [toy_ability]);
    choose(&mut engine, toy_ability);
    assert_eq!(aims(&mut engine, probe, 1), [prowess]);
    choose(&mut engine, prowess);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20 + 10 + 2, "the toy's ability twice");
    let power = |engine: &Bench| {
        engine
            .state()
            .object(monk)
            .and_then(|monk| monk.characteristics().power)
    };
    assert_eq!(power(&engine), Some(3), "prowess twice");
}

/// Unearth is an activated ability (CR 702.84a), so no triggered one.
#[test]
fn an_unearth_ability_was_activated() {
    static ACTIVATED: Filter = Filter::ActivatedAbilityFrom(&Filter::Any);
    static EITHER: Filter = Filter::AbilityFrom(&Filter::CREATURE);
    static TRIGGERED: Filter = Filter::TriggeredAbilityFrom(&Filter::Any);
    static RISER_ABILITIES: &[AbilityDef] = &[AbilityDef::Unearth {
        cost: baylee_cards_dsl::Cost::FREE,
    }];
    let cards = || {
        vec![card(
            RISER,
            creature_face("Riser", "{0}", 2, 2),
            KeywordSet::EMPTY,
            RISER_ABILITIES,
        )]
    };
    for (revision, activated) in [(5, false), (6, true)] {
        let mut engine = bench_at(
            revision,
            9734,
            cards(),
            [Seat::default().holding(&[RISER]), Seat::default()],
        );
        to_main(&mut engine, me());
        let riser = the(&engine, ZoneLocation::Hand(me()), RISER);
        engine
            .dev_state_mut(me())
            .expect("dev commands")
            .move_object(
                riser,
                ZoneLocation::Graveyard(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("into the graveyard");
        engine.refresh_offer();
        activate(&mut engine, me(), riser, 0);
        let state = engine.state();
        let ability = state.object(top(&engine)).expect("the unearth ability");
        let matches = |filter| crate::eval::matches(filter, state, ability, me(), riser);
        assert_eq!(matches(&ACTIVATED), activated, "rules revision {revision}");
        assert!(matches(&EITHER));
        assert!(!matches(&TRIGGERED));
    }
}

const TRICKSTER: u32 = 9740;
const COUNTERS: u32 = 9741;
const BUDDY: u32 = 9742;

/// "Each creature you control that you've put one or more +1/+1 counters on
/// this turn has hexproof": of this turn, by you, and on the creature as it
/// is now.
#[test]
#[allow(clippy::too_many_lines)] // One game from the board to its last check.
fn a_creature_you_put_a_counter_on_this_turn_is_marked_until_the_turn_ends() {
    static MARKED: Filter = Filter::And(&[
        Filter::YOUR_CREATURE,
        Filter::YouPutCounterOnThisTurn(Some(CounterKind::P1P1)),
    ]);
    static ANY_KIND: Amount = Amount::CountOf {
        filter: &Filter::And(&[
            Filter::ControlledByYou,
            Filter::YouPutCounterOnThisTurn(None),
        ]),
        zone: ZoneSel::Battlefield,
    };
    static TRICKSTER_ABILITIES: &[AbilityDef] = &[
        baylee_cards_dsl::static_ability!(
            MARKED,
            baylee_cards_dsl::Modifier::AddKeyword(KeywordSet::HEXPROOF)
        ),
        free(&[Effect::GainLife { amount: ANY_KIND }], None),
        free(
            &[Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::Fixed(1),
            }],
            Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        ),
    ];
    static COUNTERS_ABILITIES: &[AbilityDef] = &[free(
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    )];
    let cards = vec![
        card(
            TRICKSTER,
            creature_face("Trickster", "{0}", 1, 1),
            KeywordSet::EMPTY,
            TRICKSTER_ABILITIES,
        ),
        card(
            COUNTERS,
            face("Font", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            COUNTERS_ABILITIES,
        ),
        card(
            BUDDY,
            creature_face("Buddy", "{0}", 1, 1),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench_now(
        9740,
        cards,
        [
            Seat::with(&[TRICKSTER, COUNTERS, BUDDY]),
            Seat::with(&[COUNTERS]),
        ],
    );
    to_main(&mut engine, me());
    let trickster = the(&engine, ZoneLocation::Battlefield, TRICKSTER);
    let buddy = the(&engine, ZoneLocation::Battlefield, BUDDY);
    let font = |engine: &Bench, seat| {
        objects(engine, ZoneLocation::Battlefield, COUNTERS)
            .into_iter()
            .find(|&id| engine.state().object(id).unwrap().controller == seat)
            .expect("a font")
    };
    let hexproof = |engine: &Bench, id| {
        engine
            .state()
            .object(id)
            .expect("on the battlefield")
            .characteristics()
            .keywords
            .contains(KeywordSet::HEXPROOF)
    };
    assert!(engine.state().per_turn.counter_placers.tracked);

    // An opponent's counter does not count, and neither does another kind.
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    let mine = font(&engine, me());
    let theirs = font(&engine, them());
    engine.apply(me(), PlayerAction::PassPriority).unwrap();
    activate(&mut engine, them(), theirs, 0);
    engine
        .apply(
            them(),
            PlayerAction::ChooseTargets {
                objects: vec![buddy],
                players: vec![],
            },
        )
        .unwrap();
    walk_until(&mut engine, |e| {
        e.state().zones.stack_is_empty()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    assert_eq!(plus_counters(&engine, buddy), 1);
    assert!(!hexproof(&engine, buddy), "their counter");
    activate(&mut engine, me(), trickster, 2);
    choose(&mut engine, buddy);
    settle(&mut engine, me());
    assert!(!hexproof(&engine, buddy), "a charge counter");

    activate(&mut engine, me(), mine, 0);
    choose(&mut engine, buddy);
    settle(&mut engine, me());
    assert!(hexproof(&engine, buddy));
    assert!(!hexproof(&engine, trickster));
    activate(&mut engine, me(), trickster, 1);
    settle(&mut engine, me());
    assert_eq!(
        life(&engine, me()),
        21,
        "one permanent, whatever the counters"
    );

    walk_until(&mut engine, |e| {
        e.state().turn.active == them()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    assert_eq!(plus_counters(&engine, buddy), 2, "the counters stay");
    assert!(!hexproof(&engine, buddy), "the turn is over");
}

const WORKSHOP: u32 = 9750;
const RUNT: u32 = 9751;
const PLAIN: u32 = 9752;

const fn on_a_creature(effects: &'static [Effect]) -> AbilityDef {
    free(
        effects,
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    )
}

const fn this_turn(modifier: baylee_cards_dsl::Modifier) -> Effect {
    Effect::ModifyTargets {
        modifier,
        duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
    }
}

/// CR 208.4b: base power is what a layer up to 7b made of it. Counters, +X/+Y
/// and a switch leave it; an effect that sets power is one; the creature that
/// died is asked about what it last was.
#[test]
#[allow(clippy::too_many_lines)] // One game from the board to its last check.
fn base_power_ignores_what_changes_power_without_setting_it() {
    use baylee_cards_dsl::{AmountCmp, Modifier};
    static RAISED: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::PowerAgainstBase(AmountCmp::NotEqual),
    ]);
    // Two effects of layer 7c: the second asks after the first changed it.
    static ONES: Filter = Filter::And(&[Filter::ARTIFACT, Filter::BasePower(AmountCmp::Equal, 1)]);
    static WORKSHOP_ABILITIES: &[AbilityDef] = &[
        on_a_creature(&[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }]),
        on_a_creature(&[this_turn(Modifier::SetPT(4, 3))]),
        on_a_creature(&[this_turn(Modifier::SwitchPT)]),
        on_a_creature(&[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))]),
        on_a_creature(&[this_turn(Modifier::ModifyPT(-1, 0))]),
        triggered!(
            Trigger::Dies(&RAISED),
            &[Effect::GainLife {
                amount: Amount::Fixed(10),
            }]
        ),
        baylee_cards_dsl::static_ability!(ONES, Modifier::ModifyPT(1, 0)),
        baylee_cards_dsl::static_ability!(ONES, Modifier::ModifyPT(1, 0)),
    ];
    let runt = |index| {
        card(
            index,
            creature_face("Runt", "{0}", 1, 2),
            KeywordSet::EMPTY,
            &[],
        )
    };
    let cards = vec![
        card(
            WORKSHOP,
            face("Workshop", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            WORKSHOP_ABILITIES,
        ),
        runt(RUNT),
        card(
            PLAIN,
            FaceDef {
                types: TypeSet::ARTIFACT.union(TypeSet::CREATURE),
                ..creature_face("Drone", "{0}", 1, 2)
            },
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench_now(
        9750,
        cards,
        [Seat::with(&[WORKSHOP, RUNT, RUNT, PLAIN]), Seat::default()],
    );
    to_main(&mut engine, me());
    let workshop = the(&engine, ZoneLocation::Battlefield, WORKSHOP);
    let drone = the(&engine, ZoneLocation::Battlefield, PLAIN);
    let runts = objects(&engine, ZoneLocation::Battlefield, RUNT);
    let (runt, twin) = (runts[0], runts[1]);
    let sizes = |engine: &Bench, id| {
        let object = engine.state().object(id).expect("on the battlefield");
        let c = object.characteristics();
        (
            (c.power.unwrap(), c.toughness.unwrap()),
            (c.base_power().unwrap(), c.base_toughness().unwrap()),
        )
    };
    let is = |engine: &Bench, id, filter: &Filter| {
        let state = engine.state();
        crate::eval::matches(filter, state, state.object(id).unwrap(), me(), workshop)
    };
    let use_on = |engine: &mut Bench, ability, target| {
        activate(engine, me(), workshop, ability);
        choose(engine, target);
        settle(engine, me());
    };
    let one = Filter::BasePower(AmountCmp::Equal, 1);
    let greater = Filter::PowerAgainstBase(AmountCmp::GreaterThan);
    let less = Filter::PowerAgainstBase(AmountCmp::LessThan);

    assert_eq!(sizes(&engine, drone), ((3, 2), (1, 2)), "both anthems");
    assert_eq!(sizes(&engine, runt), ((1, 2), (1, 2)));
    assert!(is(&engine, runt, &one) && !is(&engine, runt, &greater));

    use_on(&mut engine, 0, runt);
    assert_eq!(sizes(&engine, runt), ((2, 3), (1, 2)), "a counter");
    assert!(is(&engine, runt, &one) && is(&engine, runt, &greater));
    assert!(is(
        &engine,
        runt,
        &Filter::BaseToughness(AmountCmp::AtMost, 2)
    ));

    use_on(&mut engine, 2, runt);
    assert_eq!(sizes(&engine, runt), ((3, 2), (1, 2)), "a switch");

    use_on(&mut engine, 1, runt);
    assert_eq!(sizes(&engine, runt), ((4, 5), (4, 3)), "set to 4/3");
    assert!(!is(&engine, runt, &one));

    // Below its base power, and back to it.
    use_on(&mut engine, 4, twin);
    assert!(is(&engine, twin, &less) && is(&engine, twin, &RAISED));
    use_on(&mut engine, 0, twin);
    assert_eq!(sizes(&engine, twin), ((1, 3), (1, 2)));
    assert!(!is(&engine, twin, &RAISED), "one less and one more");
    use_on(&mut engine, 3, twin);
    assert_eq!(life(&engine, me()), 20, "it died with its base power");
    use_on(&mut engine, 0, runt);
    let before = sizes(&engine, runt);
    assert_ne!(before.0.0, before.1.0);
    use_on(&mut engine, 3, runt);
    assert_eq!(life(&engine, me()), 30, "its power was different");
}

/// A game no card of which asks keeps no base power, so its hashes are the
/// ones they were.
#[test]
fn base_power_is_kept_only_for_a_card_that_asks() {
    let cards = vec![card(
        RUNT,
        creature_face("Runt", "{0}", 1, 2),
        KeywordSet::EMPTY,
        &[],
    )];
    let mut engine = bench_now(9751, cards, [Seat::with(&[RUNT]), Seat::default()]);
    to_main(&mut engine, me());
    let runt = the(&engine, ZoneLocation::Battlefield, RUNT);
    let state = engine.dev_state_mut(me()).expect("dev commands");
    state
        .object_mut(runt)
        .expect("the runt")
        .counters
        .set(CounterKind::P1P1, 2);
    state.invalidate_projections();
    state.refresh_characteristics();
    assert!(!state.per_turn.track_base_pt.0);
    let c = state.object(runt).expect("the runt").characteristics();
    assert_eq!((c.power, c.base_pt), (Some(3), None));
}

const HATCHERY: u32 = 9760;
const HATCHLING: u32 = 9761;

/// "Whenever one or more creatures you control with base power 0 deal combat
/// damage to a player, … equal to the damage dealt": the damage of all of
/// them and of no other creature, once.
#[test]
fn the_damage_those_creatures_dealt_is_that_of_all_of_them() {
    use baylee_cards_dsl::{AmountCmp, Modifier};
    static ZEROS: Filter = Filter::And(&[
        Filter::YOUR_CREATURE,
        Filter::BasePower(AmountCmp::Equal, 0),
    ]);
    static HATCHERY_ABILITIES: &[AbilityDef] = &[
        baylee_cards_dsl::static_ability!(ZEROS, Modifier::ModifyPT(2, 0)),
        triggered!(
            Trigger::OneOrMoreDealCombatDamageToPlayer(&ZEROS),
            &[Effect::GainLife {
                amount: Amount::EventAmount,
            }]
        ),
    ];
    let cards = || {
        vec![
            card(
                HATCHERY,
                face("Hatchery", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                HATCHERY_ABILITIES,
            ),
            card(
                HATCHLING,
                creature_face("Hatchling", "{0}", 0, 3),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                RUNT,
                creature_face("Runt", "{0}", 1, 2),
                KeywordSet::EMPTY,
                &[],
            ),
        ]
    };
    for (revision, gained) in [(5, 2), (6, 4)] {
        let mut engine = bench_at(
            revision,
            9760,
            cards(),
            [
                Seat::with(&[HATCHERY, HATCHLING, RUNT, HATCHLING]),
                Seat::default(),
            ],
        );
        let mut attackers = objects(&engine, ZoneLocation::Battlefield, HATCHLING);
        attackers.push(the(&engine, ZoneLocation::Battlefield, RUNT));
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
        );
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: attackers
                        .iter()
                        .map(|id| (*id, baylee_core::ids::Defender::Player(them())))
                        .collect(),
                },
            )
            .expect("the attack is legal");
        walk_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
        assert_eq!(life(&engine, them()), 20 - 5);
        assert_eq!(
            life(&engine, me()),
            20 + gained,
            "rules revision {revision}"
        );
    }
}

const ORB: u32 = 9770;
const GREETER: u32 = 9771;
const OBSERVER: u32 = 9772;
const PUPIL: u32 = 9773;
const SHRINE: u32 = 9774;
const GHOST: u32 = 9775;

/// "Artifacts and creatures entering don't cause abilities to trigger": no
/// ability at all, printed, of a keyword or in a graveyard, the permanent's
/// own included; and nothing else is stopped.
#[test]
#[allow(clippy::too_many_lines)] // One game from the board to its last check.
fn what_enters_silently_triggers_nobody() {
    use baylee_cards_dsl::{ReplacementRule, TriggerZone};
    static ORB_ABILITIES: &[AbilityDef] = &[AbilityDef::Replacement(
        ReplacementRule::EntryTriggerSuppress(&Filter::ARTIFACT_OR_CREATURE),
    )];
    static GREETER_ABILITIES: &[AbilityDef] = &[
        triggered!(
            Trigger::ETB,
            &[Effect::GainLife {
                amount: Amount::Fixed(1),
            }]
        ),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::GainLife {
                amount: Amount::Fixed(1000),
            }]
        ),
    ];
    static OBSERVER_ABILITIES: &[AbilityDef] = &[
        triggered!(
            Trigger::EntersBattlefield(&Filter::Any),
            &[Effect::GainLife {
                amount: Amount::Fixed(10),
            }]
        ),
        on_a_creature(&[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))]),
    ];
    static GHOST_ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::EntersBattlefield(&Filter::Any),
        &[Effect::GainLife {
            amount: Amount::Fixed(100),
        }],
        zone = TriggerZone::Graveyard
    )];
    let cards = || {
        vec![
            card(
                ORB,
                face("Orb", "{0}", TypeSet::ARTIFACT),
                KeywordSet::EMPTY,
                ORB_ABILITIES,
            ),
            card(
                GREETER,
                creature_face("Greeter", "{0}", 3, 3),
                KeywordSet::EMPTY,
                GREETER_ABILITIES,
            ),
            card(
                OBSERVER,
                face("Observer", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                OBSERVER_ABILITIES,
            ),
            card(
                PUPIL,
                creature_face("Pupil", "{0}", 1, 1),
                KeywordSet::EVOLVE,
                &[],
            ),
            card(
                SHRINE,
                face("Shrine", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                &[],
            ),
            card(
                GHOST,
                face("Ghost", "{0}", TypeSet::ENCHANTMENT),
                KeywordSet::EMPTY,
                GHOST_ABILITIES,
            ),
        ]
    };
    // Life gained by the Greeter, the Shrine and the Orb, and the Pupil's
    // counters, first without an Orb on the battlefield.
    for (orb, greeter, shrine, second_orb, counters) in
        [(false, 111, 110, 0, 1), (true, 0, 110, 0, 0)]
    {
        let mut board = vec![OBSERVER, PUPIL];
        if orb {
            board.push(ORB);
        }
        let mut engine = bench_now(
            9770,
            cards(),
            [
                Seat::with(&board).holding(&[GREETER, SHRINE, ORB, GHOST]),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        let ghost = the(&engine, ZoneLocation::Hand(me()), GHOST);
        engine
            .dev_state_mut(me())
            .expect("dev commands")
            .move_object(
                ghost,
                ZoneLocation::Graveyard(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("into the graveyard");
        engine.refresh_offer();
        let mut enter = |index| {
            let before = life(&engine, me());
            cast(&mut engine, index);
            settle(&mut engine, me());
            life(&engine, me()) - before
        };
        assert_eq!(enter(GREETER), greeter, "the creature, with an Orb: {orb}");
        assert_eq!(enter(SHRINE), shrine, "neither artifact nor creature");
        assert_eq!(enter(ORB), second_orb, "an Orb silences its own entry");
        let pupil = the(&engine, ZoneLocation::Battlefield, PUPIL);
        assert_eq!(plus_counters(&engine, pupil), counters, "evolve");
        let observer = the(&engine, ZoneLocation::Battlefield, OBSERVER);
        let greeter = the(&engine, ZoneLocation::Battlefield, GREETER);
        let before = life(&engine, me());
        activate(&mut engine, me(), observer, 1);
        choose(&mut engine, greeter);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + 1000, "it dies aloud");
    }
}

const MENTOR: u32 = 9780;
const CHAMPION: u32 = 9781;

/// "Power-up abilities of other creatures you control cost {3} less to
/// activate": of that kind, of others, of yours.
#[test]
fn power_up_abilities_of_your_other_creatures_cost_less() {
    use baylee_cards_dsl::{ActivatedAbilityKind, CostReduction, Modifier, PlayerRel};
    const FOUR: baylee_cards_dsl::Cost = baylee_cards_dsl::Cost {
        mana: baylee_core::mana::ManaCost::parse("{4}"),
        parts: &[],
    };
    const GAIN: &[Effect] = &[Effect::GainLife {
        amount: Amount::Fixed(1),
    }];
    const POWER_UP: AbilityDef = baylee_cards_dsl::activated!(
        FOUR,
        GAIN,
        limit = baylee_cards_dsl::ActivationLimit::OncePerPermanent,
        cost_reduction = Some(CostReduction::OwnManaCostIfEnteredThisTurn)
    );
    static OTHERS: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::Another]);
    // The reader names every player and leaves "you control" to the filter.
    const fn mentor(who: PlayerRel) -> [AbilityDef; 2] {
        [
            baylee_cards_dsl::static_ability!(
                OTHERS,
                Modifier::ActivatedAbilitiesWithKeywordCostLess {
                    who,
                    keyword: ActivatedAbilityKind::PowerUp,
                    amount: Amount::Fixed(3),
                }
            ),
            POWER_UP,
        ]
    }
    static MENTOR_ABILITIES: [&[AbilityDef]; 2] =
        [&mentor(PlayerRel::You), &mentor(PlayerRel::EachPlayer)];
    static HERO_ABILITIES: &[AbilityDef] = &[POWER_UP, baylee_cards_dsl::activated!(FOUR, GAIN)];
    let cards = |form: usize| {
        vec![
            card(
                MENTOR,
                creature_face("Mentor", "{0}", 6, 5),
                KeywordSet::EMPTY,
                MENTOR_ABILITIES[form],
            ),
            card(
                CHAMPION,
                creature_face("Hero", "{0}", 1, 1),
                KeywordSet::EMPTY,
                HERO_ABILITIES,
            ),
        ]
    };
    for (form, mine, theirs, offered) in [
        (0, vec![MENTOR, CHAMPION], vec![], vec![(CHAMPION, 0)]),
        (0, vec![CHAMPION], vec![MENTOR], vec![]),
        (1, vec![MENTOR, CHAMPION], vec![], vec![(CHAMPION, 0)]),
        (1, vec![CHAMPION], vec![MENTOR], vec![]),
    ] {
        let mut engine = bench_now(9780, cards(form), [Seat::with(&mine), Seat::with(&theirs)]);
        to_main(&mut engine, me());
        engine.dev_state_mut(me()).expect("dev commands").players[0]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Green, 1);
        engine.refresh_offer();
        let mut found: Vec<(u32, u32)> = offer(&engine)
            .1
            .abilities
            .iter()
            .map(|&(source, ability)| {
                let card = engine.state().object(source).unwrap().card.unwrap();
                (card.index.get(), ability)
            })
            .collect();
        found.retain(|&(card, _)| card == CHAMPION || card == MENTOR);
        assert_eq!(found, offered);
        if mine.contains(&MENTOR) {
            let hero = the(&engine, ZoneLocation::Battlefield, CHAMPION);
            activate(&mut engine, me(), hero, 0);
            settle(&mut engine, me());
            assert_eq!(life(&engine, me()), 21);
        }
    }
}

const GANG: u32 = 9790;
const BEAST: u32 = 9791;

/// "Creature spells you control and creature cards you own in any zone other
/// than the battlefield or the stack get +3/+3."
#[test]
fn creature_spells_and_cards_elsewhere_are_bigger() {
    use baylee_cards_dsl::{Modifier, ZoneRef};
    static ELSEWHERE: Filter = Filter::Or(&[
        Filter::And(&[
            Filter::CREATURE,
            Filter::ControlledByYou,
            Filter::InZone(ZoneRef::Stack),
        ]),
        Filter::And(&[
            Filter::CREATURE,
            Filter::OwnedByYou,
            Filter::InZone(ZoneRef::NotBattlefield),
            Filter::Not(&Filter::InZone(ZoneRef::Stack)),
        ]),
    ]);
    static HERE: Filter = Filter::And(&[
        Filter::CREATURE,
        Filter::Another,
        Filter::ControlledByYou,
        Filter::Not(&Filter::Attacking),
        Filter::Not(&Filter::Blocking),
        Filter::InZone(ZoneRef::Battlefield),
    ]);
    static GANG_ABILITIES: &[AbilityDef] = &[
        baylee_cards_dsl::static_ability!(HERE, Modifier::ModifyPT(3, 3)),
        baylee_cards_dsl::static_ability!(ELSEWHERE, Modifier::ModifyPT(3, 3)),
    ];
    let cards = vec![
        card(
            GANG,
            face("Gang", "{0}", TypeSet::ENCHANTMENT),
            KeywordSet::EMPTY,
            GANG_ABILITIES,
        ),
        card(
            BEAST,
            creature_face("Beast", "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench_now(
        9790,
        cards,
        [
            Seat::with(&[GANG, BEAST]).holding(&[BEAST, BEAST]),
            Seat::default().holding(&[BEAST]),
        ],
    );
    to_main(&mut engine, me());
    let size = |engine: &Bench, id: ObjectId| {
        let c = engine.state().object(id).unwrap().characteristics();
        (c.power.unwrap(), c.toughness.unwrap())
    };
    let mine = objects(&engine, ZoneLocation::Hand(me()), BEAST);
    let theirs = the(&engine, ZoneLocation::Hand(them()), BEAST);
    let out = the(&engine, ZoneLocation::Battlefield, BEAST);
    assert_eq!(size(&engine, mine[0]), (5, 5), "in my hand");
    assert_eq!(size(&engine, theirs), (2, 2), "in their hand");
    assert_eq!(size(&engine, out), (5, 5), "on the battlefield");
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(
            mine[1],
            ZoneLocation::Graveyard(me()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("into the graveyard");
    // What every engine step does before it asks anything.
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .refresh_characteristics();
    engine.refresh_offer();
    assert_eq!(size(&engine, mine[1]), (5, 5), "in my graveyard");
    engine
        .apply(me(), PlayerAction::CastSpell { card: mine[0] })
        .expect("a free creature is cast");
    assert_eq!(size(&engine, top(&engine)), (5, 5), "as a spell");
    settle(&mut engine, me());
    assert_eq!(size(&engine, mine[0]), (5, 5), "once it entered");
}

const TWICE: u32 = 9800;
const SCRAP: u32 = 9801;

/// "Draw a card. If this spell wasn't cast from your hand, draw two cards
/// instead. Flashback—Discard a card."
#[test]
#[allow(clippy::too_many_lines)] // One game from the board to its last check.
fn a_flashback_cost_may_discard_a_card() {
    use baylee_cards_dsl::CostPart;
    const FROM_HAND: Condition = Condition::All(&[
        Condition::SourceWasCastByYou,
        Condition::SourceMatches(&Filter::CastFromHand),
    ]);
    static ABILITIES: &[AbilityDef] = &[spell!(&[
        Effect::IfCondition {
            condition: FROM_HAND,
            then: &[Effect::DrawCards {
                amount: Amount::Fixed(1),
            }],
            otherwise: &[],
        },
        Effect::IfCondition {
            condition: Condition::Not(&FROM_HAND),
            then: &[Effect::DrawCards {
                amount: Amount::Fixed(2),
            }],
            otherwise: &[],
        },
    ])];
    let cards = vec![
        card(
            TWICE,
            FaceDef {
                flashback_parts: &[CostPart::Discard(&Filter::Any)],
                rare: rare(FaceRare {
                    flashback: Some(baylee_core::mana::ManaCost::ZERO),
                    ..FaceRare::NONE
                }),
                ..face("Twice", "{0}", TypeSet::SORCERY)
            },
            KeywordSet::EMPTY,
            ABILITIES,
        ),
        card(
            SCRAP,
            creature_face("Scrap", "{9}", 1, 1),
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench_now(
        9800,
        cards,
        [Seat::default().holding(&[TWICE]), Seat::default()],
    );
    to_main(&mut engine, me());
    let hand = |engine: &Bench| engine.state().zones.list(ZoneLocation::Hand(me())).clone();
    let held = hand(&engine).len();
    let twice = cast(&mut engine, TWICE);
    settle(&mut engine, me());
    assert_eq!(hand(&engine).len(), held, "one card for the one cast");
    assert_eq!(
        engine.state().object(twice).unwrap().zone,
        crate::zone::Zone::Graveyard
    );
    // With no card to discard the cost can't be paid (CR 118.3).
    let drawn = hand(&engine);
    for &id in &drawn {
        engine
            .dev_state_mut(me())
            .expect("dev commands")
            .move_object(
                id,
                ZoneLocation::Library(me()),
                crate::zone::ZonePosition::Bottom,
                crate::event::Cause::Effect,
            )
            .expect("back into the library");
    }
    engine.refresh_offer();
    assert!(!offer(&engine).1.castable.contains(&twice));
    let scrap = drawn[0];
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .move_object(
            scrap,
            ZoneLocation::Hand(me()),
            crate::zone::ZonePosition::Top,
            crate::event::Cause::Effect,
        )
        .expect("into the hand");
    engine.refresh_offer();
    assert!(offer(&engine).1.castable.contains(&twice));
    engine
        .apply(me(), PlayerAction::CastSpell { card: twice })
        .expect("the flashback is begun");
    let Pending::ChooseCards { options, .. } = engine.pending() else {
        panic!("which card is discarded: {:?}", engine.pending());
    };
    assert_eq!(options.as_slice(), &[scrap]);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![scrap],
            },
        )
        .expect("the card is discarded");
    assert_eq!(
        engine.state().object(scrap).unwrap().zone,
        crate::zone::Zone::Graveyard
    );
    settle(&mut engine, me());
    assert_eq!(hand(&engine).len(), 2, "two cards for the second cast");
    assert_eq!(
        engine.state().object(twice).unwrap().zone,
        crate::zone::Zone::Exile
    );
}

const EXCRUCIATOR: u32 = 9812;

/// "When this creature enters, if it was cast, each player exiles all but the
/// bottom six cards of their library face down", with the creature gone before
/// the ability resolves (CR 113.7a).
#[test]
fn a_library_is_exiled_by_a_creature_that_is_gone() {
    use baylee_cards_dsl::PlayerRel;
    static ABILITIES: &[AbilityDef] = &[triggered!(
        Trigger::ETB,
        &[Effect::ExileAllButBottom {
            who: PlayerRel::EachPlayer,
            keep: 6,
            face_down: true,
        }],
        condition = Some(Condition::SourceWasCast)
    )];
    static KILL: &[AbilityDef] = &[spell!(
        &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    )];
    for killed in [false, true] {
        let cards = vec![
            card(
                EXCRUCIATOR,
                creature_face("Excruciator", "{0}", 6, 6),
                KeywordSet::FLYING,
                ABILITIES,
            ),
            card(
                RAPTURE,
                face("Kill", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                KILL,
            ),
        ];
        let mut engine = bench_now(
            9812,
            cards,
            [
                Seat::default().holding(&[EXCRUCIATOR, RAPTURE]),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        let demon = cast(&mut engine, EXCRUCIATOR);
        walk_until(&mut engine, |e| triggered(e, demon) == 1);
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
        );
        if killed {
            cast(&mut engine, RAPTURE);
            choose(&mut engine, demon);
            walk_until(&mut engine, |e| {
                e.state().object(demon).unwrap().zone == crate::zone::Zone::Graveyard
            });
            assert_eq!(triggered(&engine, demon), 1, "its ability is still there");
        }
        settle(&mut engine, me());
        for seat in [me(), them()] {
            let zones = &engine.state().zones;
            assert_eq!(
                zones.list(ZoneLocation::Library(seat)).len(),
                6,
                "killed: {killed}"
            );
            let exiled = zones.list(ZoneLocation::Exile(seat));
            assert!(exiled.len() > 6);
            assert!(exiled.iter().all(|id| {
                let status = engine.state().object(*id).unwrap().status;
                status.contains(crate::object::Status::FACE_DOWN)
            }));
        }
    }
}

const RAPTURE: u32 = 9810;
const VEIL: u32 = 9811;

/// "Exile all but the bottom card of each opponent's library", and "each
/// player exiles all but the bottom six cards of their library face down".
#[test]
fn a_library_keeps_only_its_bottom_cards() {
    use baylee_cards_dsl::PlayerRel;
    static OPEN: &[AbilityDef] = &[spell!(&[Effect::ExileAllButBottom {
        who: PlayerRel::EachOpponent,
        keep: 1,
        face_down: false,
    }])];
    static HIDDEN: &[AbilityDef] = &[spell!(&[Effect::ExileAllButBottom {
        who: PlayerRel::EachPlayer,
        keep: 6,
        face_down: true,
    }])];
    let cards = vec![
        card(
            RAPTURE,
            face("Rapture", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            OPEN,
        ),
        card(
            VEIL,
            face("Veil", "{0}", TypeSet::SORCERY),
            KeywordSet::EMPTY,
            HIDDEN,
        ),
    ];
    let mut engine = bench_now(
        9810,
        cards,
        [Seat::default().holding(&[RAPTURE, VEIL]), Seat::default()],
    );
    to_main(&mut engine, me());
    let list = |engine: &Bench, at: ZoneLocation| engine.state().zones.list(at).clone();
    let library = |engine: &Bench, seat| list(engine, ZoneLocation::Library(seat));
    let exile = |engine: &Bench, seat| list(engine, ZoneLocation::Exile(seat));
    let hidden = |engine: &Bench, seat| {
        exile(engine, seat)
            .into_iter()
            .filter(|&id| {
                engine
                    .state()
                    .object(id)
                    .unwrap()
                    .status
                    .contains(crate::object::Status::FACE_DOWN)
            })
            .count()
    };
    let before = [library(&engine, me()), library(&engine, them())];
    assert!(before.iter().all(|cards| cards.len() > 7));

    cast(&mut engine, VEIL);
    settle(&mut engine, me());
    for (seat, before) in [me(), them()].into_iter().zip(&before) {
        assert_eq!(library(&engine, seat), before[..6], "the bottom of it");
        assert_eq!(exile(&engine, seat).len(), before.len() - 6);
        assert_eq!(hidden(&engine, seat), before.len() - 6);
    }
    // A library of no more cards than stay loses none.
    cast(&mut engine, RAPTURE);
    settle(&mut engine, me());
    assert_eq!(library(&engine, me()), before[0][..6]);
    assert_eq!(library(&engine, them()), before[1][..1]);
    assert_eq!(exile(&engine, them()).len(), before[1].len() - 1);
    assert_eq!(hidden(&engine, them()), before[1].len() - 6);
}

const GUARDED: u32 = 9820;
const BOLT: u32 = 9821;

/// "Ward—Discard a card or pay {2}": either one is enough, the second is only
/// asked of a player who did not do the first, and neither counters the spell.
#[test]
fn a_ward_that_is_a_choice_takes_either_payment() {
    use baylee_cards_dsl::{CostPart, PlayerRel};
    static WARD: &[AbilityDef] = &[triggered!(
        Trigger::Ward,
        &[Effect::PlayerMayPayCostOr {
            player: PlayerRel::ControllerOfTarget,
            cost: &CostPart::Discard(&Filter::Any),
            effect: &Effect::PlayerMayPayOr {
                player: PlayerRel::ControllerOfTarget,
                mana: Amount::Fixed(2),
                effect: &Effect::CounterTargetSpellOrAbility,
            },
        }]
    )];
    static KILL: &[AbilityDef] = &[on_a_spell(&[Effect::destroy(TargetSpec::Object(
        &Filter::CREATURE,
    ))])];
    const fn on_a_spell(effects: &'static [Effect]) -> AbilityDef {
        spell!(
            effects,
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        )
    }
    let cards = || {
        vec![
            card(
                GUARDED,
                creature_face("Guarded", "{0}", 5, 5),
                KeywordSet::EMPTY,
                WARD,
            ),
            card(
                BOLT,
                face("Bolt", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                KILL,
            ),
        ]
    };
    for (discards, pays, dies) in [
        (true, false, true),
        (false, true, true),
        (false, false, false),
    ] {
        let mut engine = bench_now(
            9820,
            cards(),
            [
                Seat::default().holding(&[BOLT, BOLT]),
                Seat::with(&[GUARDED]),
            ],
        );
        to_main(&mut engine, me());
        engine.dev_state_mut(me()).expect("dev commands").players[0]
            .mana_pool
            .add(baylee_core::mana::ManaColor::Red, 2);
        let guarded = the(&engine, ZoneLocation::Battlefield, GUARDED);
        let bolt = objects(&engine, ZoneLocation::Hand(me()), BOLT)[0];
        engine.refresh_offer();
        engine
            .apply(me(), PlayerAction::CastSpell { card: bolt })
            .expect("a free spell is cast");
        choose(&mut engine, guarded);
        walk_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. })
        });
        let hand = engine.state().zones.list(ZoneLocation::Hand(me())).len();
        let Pending::ChooseCards {
            player,
            options,
            min: 0,
            max: 1,
            ..
        } = engine.pending().clone()
        else {
            panic!("a card may be discarded: {:?}", engine.pending());
        };
        assert_eq!((player, options.len()), (me(), hand));
        let objects = if discards { vec![options[0]] } else { vec![] };
        engine
            .apply(me(), PlayerAction::ChooseObjects { objects })
            .expect("the first half is answered");
        if discards {
            assert!(!matches!(engine.pending(), Pending::YesNo { .. }));
        } else {
            assert!(matches!(engine.pending(), Pending::YesNo { player, .. } if *player == me()));
            engine
                .apply(me(), PlayerAction::YesNo(pays))
                .expect("the second half is answered");
        }
        settle(&mut engine, me());
        assert_eq!(
            objects_of(&engine, GUARDED) == 0,
            dies,
            "discards {discards}, pays {pays}"
        );
        let left = engine.state().zones.list(ZoneLocation::Hand(me())).len();
        assert_eq!(left, hand - usize::from(discards));
    }
}

fn objects_of(engine: &Bench, index: u32) -> usize {
    objects(engine, ZoneLocation::Battlefield, index).len()
}
