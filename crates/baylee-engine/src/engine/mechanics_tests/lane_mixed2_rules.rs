//! The rules of the lane "mixed2" (`StaticRule`), each beside the permanent or
//! the act it is not about.

use super::*;
use baylee_cards_dsl::prelude::static_ability;
use baylee_cards_dsl::{
    ActivationTiming, Amount, CostPart, CounterKind, Duration, Filter, Modifier, StaticRule,
    TapPower, TapUse, TargetReq, TargetSpec, Trigger, activated, cost, triggered,
};
use baylee_core::generated::subtypes::{artifact, creature};

const VEHICLE: u32 = 9850;
const MOUNT: u32 = 9851;
const SHIP: u32 = 9852;
const PLANET: u32 = 9853;
const OX: u32 = 9854;
const HELM: u32 = 9855;
const MECHANIC: u32 = 9856;
const ORDINARY: u32 = 9857;
const WARDEN: u32 = 9858;
const REAPER: u32 = 9859;
const HOST: u32 = 9860;
const MOURNER: u32 = 9861;
const LURKER: u32 = 9862;
const WALKER: u32 = 9863;
const ANOMALY: u32 = 9864;

const STATION: AbilityDef = activated!(
    cost!(TapOther(&Filter::ANOTHER_CREATURE_YOU_CONTROL)),
    &[Effect::AddCounter {
        kind: CounterKind::Charge,
        amount: Amount::TappedPower,
    }],
    timing = ActivationTiming::SorcerySpeed
);

const fn counts(uses: &'static [TapUse], value: TapPower) -> Modifier {
    Modifier::Rule(StaticRule::TapsWithPower { uses, value })
}

const fn on_a_permanent(effects: &'static [Effect]) -> AbilityDef {
    free(
        effects,
        Some(TargetReq::one(TargetSpec::Object(&Filter::Any))),
    )
}

/// "{0}: Destroy target permanent" and "{0}: Destroy all creatures".
static REAP: &[AbilityDef] = &[
    on_a_permanent(&[Effect::destroy(TargetSpec::Object(&Filter::Any))]),
    free(
        &[Effect::DestroyAll {
            filter: &Filter::CREATURE,
            no_regen: false,
        }],
        None,
    ),
];

fn power_cards() -> Vec<&'static CardDef> {
    static STATIONED: &[AbilityDef] = &[STATION];
    static OX_AB: &[AbilityDef] = &[static_ability!(
        Filter::This,
        counts(&[TapUse::CrewVehicle], TapPower::Toughness)
    )];
    static HELM_AB: &[AbilityDef] = &[static_ability!(
        Filter::This,
        counts(
            &[TapUse::StationSpacecraft, TapUse::CrewVehicle],
            TapPower::Times(3)
        )
    )];
    static MECHANIC_AB: &[AbilityDef] = &[static_ability!(
        Filter::This,
        counts(&[TapUse::CrewVehicle], TapPower::More(2))
    )];
    static WARDEN_AB: &[AbilityDef] = &[static_ability!(
        Filter::YOUR_CREATURE,
        counts(&[TapUse::Station], TapPower::ToughnessIfGreater)
    )];
    let mut vehicle = creature_face("Vehicle", "{0}", 2, 5);
    vehicle.types = TypeSet::ARTIFACT;
    vehicle.subtypes = &[artifact::VEHICLE];
    let mut mount = creature_face("Mount", "{0}", 2, 5);
    mount.subtypes = &[creature::MOUNT];
    let ship = FaceDef {
        subtypes: &[artifact::SPACECRAFT],
        ..face("Ship", "{0}", TypeSet::ARTIFACT)
    };
    let creature = |index, name, power, toughness, abilities| {
        card(
            index,
            creature_face(name, "{0}", power, toughness),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    vec![
        card(VEHICLE, vehicle, KeywordSet::EMPTY, &[]),
        card(MOUNT, mount, KeywordSet::EMPTY, &[]),
        card(SHIP, ship, KeywordSet::EMPTY, STATIONED),
        super::super::synthetic::land(PLANET, "Planet", STATIONED),
        super::super::synthetic::land(REAPER, "Reaper", REAP),
        creature(OX, "Ox", 0, 6, OX_AB),
        creature(HELM, "Helm", 2, 2, HELM_AB),
        creature(MECHANIC, "Mechanic", 2, 1, MECHANIC_AB),
        creature(ORDINARY, "Ordinary", 1, 5, &[]),
        creature(WARDEN, "Warden", 3, 4, WARDEN_AB),
    ]
}

/// "Crews Vehicles using its toughness", "as though its power were 2 greater",
/// "were tripled": for the act and the kind of permanent it names (CR 702.122a,
/// 702.171a), and the creature's power itself stays what it is.
#[test]
fn a_creature_crews_with_what_its_rule_says() {
    let engine = bench_now(
        9850,
        power_cards(),
        [
            Seat::with(&[VEHICLE, MOUNT, OX, HELM, MECHANIC, ORDINARY]),
            Seat::default(),
        ],
    );
    let on_table = |index| the(&engine, ZoneLocation::Battlefield, index);
    let weights = |source, part: CostPart| {
        [OX, HELM, MECHANIC, ORDINARY].map(|index| {
            super::super::cost_wizard::PowerPayment::new(engine.state(), on_table(source), &part)
                .weight(on_table(index))
        })
    };
    assert_eq!(weights(VEHICLE, CostPart::Crew(3)), [6, 6, 4, 1]);
    assert_eq!(weights(MOUNT, CostPart::Saddle(3)), [0, 2, 2, 1]);
    // A crew ability that something other than a Vehicle has.
    assert_eq!(weights(MOUNT, CostPart::Crew(3)), [0, 2, 2, 1]);
    let helm = engine.state().object(on_table(HELM)).unwrap();
    assert_eq!(helm.characteristics().power, Some(2));
}

/// Stations `station` with the creature `with`, lets `meanwhile` happen while
/// the ability waits, and tells how many counters it put there.
fn stationed(
    board: &[u32],
    station: u32,
    with: u32,
    meanwhile: impl Fn(&mut Bench, ObjectId),
) -> u16 {
    let mut engine = bench_now(9851, power_cards(), [Seat::with(board), Seat::default()]);
    to_main(&mut engine, me());
    let station = the(&engine, ZoneLocation::Battlefield, station);
    let tapped = the(&engine, ZoneLocation::Battlefield, with);
    activate(&mut engine, me(), station, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![tapped],
            },
        )
        .expect("an untapped creature pays for it");
    meanwhile(&mut engine, tapped);
    settle(&mut engine, me());
    engine
        .state()
        .object(station)
        .unwrap()
        .counters
        .get(CounterKind::Charge)
}

/// Destroys `target` while the station ability waits on the stack.
fn reap(engine: &mut Bench, target: ObjectId) {
    let reaper = the(engine, ZoneLocation::Battlefield, REAPER);
    activate(engine, me(), reaper, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![target],
                players: vec![],
            },
        )
        .expect("a permanent to destroy");
    walk_until(engine, |e| {
        e.state().zones.list(ZoneLocation::Stack).len() == 1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
}

/// "Stations Spacecraft as though its power were tripled" and "each creature
/// you control with toughness greater than its power stations permanents using
/// its toughness" (CR 702.184c). The rule is asked as the ability resolves, a
/// creature that is gone as it last was, and what a permanent that is gone said
/// no longer holds: the rulings of Tapestry Warden.
#[test]
fn a_station_counts_what_the_rules_in_play_say() {
    let nothing = |_: &mut Bench, _: ObjectId| {};
    let kill_it = |engine: &mut Bench, tapped: ObjectId| reap(engine, tapped);
    let kill_the_warden = |engine: &mut Bench, _: ObjectId| {
        let warden = the(engine, ZoneLocation::Battlefield, WARDEN);
        reap(engine, warden);
    };
    let alone = &[SHIP, PLANET, REAPER, HELM, ORDINARY];
    assert_eq!(stationed(alone, SHIP, HELM, nothing), 6);
    assert_eq!(stationed(alone, PLANET, HELM, nothing), 2);
    assert_eq!(stationed(alone, SHIP, ORDINARY, nothing), 1);
    assert_eq!(stationed(alone, SHIP, HELM, kill_it), 2);

    let warded = &[SHIP, PLANET, REAPER, MECHANIC, ORDINARY, WARDEN];
    assert_eq!(stationed(warded, PLANET, ORDINARY, nothing), 5);
    assert_eq!(stationed(warded, SHIP, MECHANIC, nothing), 2);
    assert_eq!(stationed(warded, SHIP, ORDINARY, kill_it), 5);
    assert_eq!(stationed(warded, SHIP, ORDINARY, kill_the_warden), 1);
}

/// "Planeswalkers you control aren't put into their owners' graveyards for
/// having 0 loyalty" (CR 704.5i), for as long as that is said.
#[test]
fn a_planeswalker_without_loyalty_stays_while_the_rule_does() {
    static YOURS: Filter = Filter::And(&[
        Filter::HasType(TypeSet::PLANESWALKER),
        Filter::ControlledByYou,
    ]);
    static LURK: &[AbilityDef] = &[static_ability!(
        YOURS,
        Modifier::Rule(StaticRule::StaysWithoutLoyalty)
    )];
    let walker = FaceDef {
        loyalty: Some(2),
        ..face("Walker", "{0}", TypeSet::PLANESWALKER)
    };
    let cards = vec![
        card(
            LURKER,
            creature_face("Lurker", "{0}", 3, 2),
            KeywordSet::EMPTY,
            LURK,
        ),
        card(WALKER, walker, KeywordSet::EMPTY, &[]),
        super::super::synthetic::land(REAPER, "Reaper", REAP),
    ];
    let mut engine = bench_now(
        9852,
        cards,
        [Seat::with(&[LURKER, WALKER, REAPER]), Seat::with(&[WALKER])],
    );
    to_main(&mut engine, me());
    let walkers = objects(&engine, ZoneLocation::Battlefield, WALKER);
    assert_eq!(walkers.len(), 2);
    let state = engine.dev_state_mut(me()).expect("dev commands");
    for &walker in &walkers {
        let object = state.object_mut(walker).unwrap();
        object.counters.set(CounterKind::Loyalty, 0);
    }
    // Anything that lets the game look at the state again.
    let reaper = the(&engine, ZoneLocation::Battlefield, REAPER);
    activate(&mut engine, me(), reaper, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![reaper],
                players: vec![],
            },
        )
        .expect("the land itself");
    walk_until(&mut engine, |e| {
        !e.state().zones.stack_is_empty() && matches!(e.pending(), Pending::Priority { .. })
    });
    let seats = |engine: &Bench| {
        objects(engine, ZoneLocation::Battlefield, WALKER)
            .iter()
            .map(|&id| engine.state().object(id).unwrap().controller)
            .collect::<Vec<_>>()
    };
    settle(&mut engine, me());
    assert_eq!(seats(&engine), [me()], "only the opponent's is gone");

    let lurker = the(&engine, ZoneLocation::Battlefield, LURKER);
    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .object_mut(lurker)
        .unwrap()
        .damage = 2;
    walk_until(&mut engine, |e| {
        holds_priority_in(e, them(), crate::turn::Step::Main)
    });
    assert_eq!(seats(&engine), [], "nothing holds it any more");
}

/// "If its power is negative, it assigns combat damage as though its power were
/// positive" (CR 510.1a), which is no change of its power, and toughness is
/// assigned in place of it where another rule says so.
#[test]
fn a_negative_power_deals_its_amount_in_combat() {
    use baylee_cards_dsl::StaticRule::NegativePowerDealsDamage;
    static ODD: &[AbilityDef] = &[
        static_ability!(Filter::This, Modifier::Rule(NegativePowerDealsDamage)),
        free(
            &[Effect::continuous(
                &Filter::This,
                Modifier::ModifyPT(5, 0),
                Duration::UntilEndOfTurn,
            )],
            None,
        ),
        free(
            &[Effect::continuous(
                &Filter::This,
                Modifier::AssignCombatDamageUsingToughness,
                Duration::UntilEndOfTurn,
            )],
            None,
        ),
    ];
    for (ability, dealt) in [(None, 2), (Some(1), 3), (Some(2), 4)] {
        let cards = vec![
            card(
                ANOMALY,
                creature_face("Anomaly", "{0}", -2, 4),
                KeywordSet::EMPTY,
                ODD,
            ),
            card(
                OX,
                creature_face("Weakling", "{0}", -3, 4),
                KeywordSet::EMPTY,
                &[],
            ),
        ];
        let mut engine = bench_now(9853, cards, [Seat::with(&[ANOMALY, OX]), Seat::default()]);
        to_main(&mut engine, me());
        let anomaly = the(&engine, ZoneLocation::Battlefield, ANOMALY);
        if let Some(index) = ability {
            activate(&mut engine, me(), anomaly, index);
            settle(&mut engine, me());
        }
        let weakling = the(&engine, ZoneLocation::Battlefield, OX);
        walk_until(
            &mut engine,
            |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
        );
        engine
            .apply(
                me(),
                PlayerAction::DeclareAttackers {
                    attackers: [anomaly, weakling]
                        .map(|id| (id, baylee_core::ids::Defender::Player(them())))
                        .to_vec(),
                },
            )
            .expect("the attack is legal");
        walk_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
        assert_eq!(life(&engine, them()), 20 - dealt, "after {ability:?}");
    }
}

/// "For as long as this creature remains tapped, if a triggered ability of that
/// creature triggers, that ability triggers an additional time" (CR 603.2d):
/// also as the creature dies, and dies together with the one that says so
/// (CR 603.10a), and no longer once that one untapped.
#[test]
fn a_chosen_creatures_abilities_trigger_once_more() {
    static TWICE: &[AbilityDef] = &[paid(
        cost!(TapSelf),
        &[Effect::ModifyTargets {
            modifier: Modifier::Rule(StaticRule::TriggersAgain),
            duration: Duration::WhileSourceTapped {
                control: false,
                power_limited: false,
            },
        }],
        Some(TargetReq::one(TargetSpec::Object(
            &Filter::ANOTHER_CREATURE_YOU_CONTROL,
        ))),
    )];
    static MOURN: &[AbilityDef] = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::GainLife {
            amount: Amount::Fixed(3),
        }]
    )];
    // Who dies: the chosen one, its twin, both with the host, or the chosen one
    // once the host untapped.
    for (case, gained) in [("chosen", 6), ("twin", 3), ("all", 9), ("late", 3)] {
        let cards = vec![
            card(
                HOST,
                creature_face("Host", "{0}", 2, 2),
                KeywordSet::EMPTY,
                TWICE,
            ),
            card(
                MOURNER,
                creature_face("Mourner", "{0}", 1, 1),
                KeywordSet::EMPTY,
                MOURN,
            ),
            super::super::synthetic::land(REAPER, "Reaper", REAP),
        ];
        let mut engine = bench_now(
            9854,
            cards,
            [
                Seat::with(&[HOST, MOURNER, MOURNER, REAPER]),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        let host = the(&engine, ZoneLocation::Battlefield, HOST);
        let mourners = objects(&engine, ZoneLocation::Battlefield, MOURNER);
        activate(&mut engine, me(), host, 0);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![mourners[0]],
                    players: vec![],
                },
            )
            .expect("another creature");
        settle(&mut engine, me());
        if case == "late" {
            to_main(&mut engine, them());
            to_main(&mut engine, me());
        }
        let reaper = the(&engine, ZoneLocation::Battlefield, REAPER);
        if case == "all" {
            activate(&mut engine, me(), reaper, 1);
        } else {
            activate(&mut engine, me(), reaper, 0);
            let dies = mourners[usize::from(case == "twin")];
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects: vec![dies],
                        players: vec![],
                    },
                )
                .expect("a creature to destroy");
        }
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), 20 + gained, "{case}");
    }
}

/// "You may have this creature enter as a copy of any artifact or creature, …
/// it enters with additional counters on it equal to the same number and kinds
/// of counters the copied permanent has on it" (CR 614.1c, 707.2): of every
/// kind, only with the copy, and the copied one keeps its own.
#[test]
fn a_copy_enters_with_the_counters_of_what_it_copies() {
    use baylee_cards_dsl::CopyMod;
    static COPY: &[AbilityDef] = &[AbilityDef::CopyOnEnter {
        target: TargetSpec::Object(&Filter::CREATURE),
        mods: &[CopyMod::AddCountersOfCopied],
    }];
    for copies in [true, false] {
        let cards = vec![
            card(
                HOST,
                creature_face("Copier", "{0}", 3, 3),
                KeywordSet::EMPTY,
                COPY,
            ),
            card(
                MOURNER,
                creature_face("Model", "{0}", 1, 1),
                KeywordSet::EMPTY,
                &[],
            ),
        ];
        let mut engine = bench_now(
            9855,
            cards,
            [Seat::default().holding(&[HOST]), Seat::with(&[MOURNER])],
        );
        to_main(&mut engine, me());
        let model = the(&engine, ZoneLocation::Battlefield, MOURNER);
        let counters = &mut engine
            .dev_state_mut(me())
            .expect("dev commands")
            .object_mut(model)
            .unwrap()
            .counters;
        counters.set(CounterKind::P1P1, 2);
        counters.set(CounterKind::Charge, 1);
        engine.refresh_offer();
        let copier = the(&engine, ZoneLocation::Hand(me()), HOST);
        engine
            .apply(me(), PlayerAction::CastSpell { card: copier })
            .expect("a free spell is cast");
        walk_until(&mut engine, |e| {
            !matches!(e.pending(), Pending::Priority { .. })
        });
        let Pending::ChooseTargets { options, min, .. } = engine.pending().clone() else {
            panic!("what to copy: {:?}", engine.pending());
        };
        assert_eq!((options, min), (vec![model], 0));
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: if copies { vec![model] } else { vec![] },
                    players: vec![],
                },
            )
            .expect("a copy, or none");
        settle(&mut engine, me());
        let on = |id| {
            let object = engine.state().object(id).unwrap();
            [CounterKind::P1P1, CounterKind::Charge].map(|kind| object.counters.get(kind))
        };
        assert_eq!(on(model), [2, 1], "what was copied");
        assert_eq!(on(copier), if copies { [2, 1] } else { [0, 0] });
    }
}

/// "This ability costs {3} less to activate if you had [n] or more cards in
/// your starting deck" (CR 103.2a): the number the deck had as the game began,
/// however many of them are in the library now.
#[test]
fn an_ability_costs_less_for_a_big_starting_deck() {
    use baylee_cards_dsl::{Condition, CostReduction, PlayerRel};
    static STUDY: &[AbilityDef] = &[
        activated!(
            cost!("{3}"),
            &[Effect::draw(1)],
            cost_reduction = Some(CostReduction::If {
                condition: Condition::AmountAtLeast(Amount::StartingDeckSize(PlayerRel::You), 60),
                amount: 3,
            })
        ),
        activated!(
            cost!("{3}"),
            &[Effect::draw(1)],
            cost_reduction = Some(CostReduction::If {
                condition: Condition::AmountAtLeast(Amount::StartingDeckSize(PlayerRel::You), 61),
                amount: 3,
            })
        ),
    ];
    let cards = vec![card(
        HOST,
        creature_face("Reader", "{0}", 1, 3),
        KeywordSet::EMPTY,
        STUDY,
    )];
    let mut engine = bench_now(9856, cards, [Seat::with(&[HOST]), Seat::default()]);
    to_main(&mut engine, me());
    let reader = the(&engine, ZoneLocation::Battlefield, HOST);
    // The deck of the bench has sixty cards, and one of them is drawn.
    for left in [60, 59] {
        let library = engine.state().zones.list(ZoneLocation::Library(me()));
        assert_eq!(library.len(), left);
        let (_, legal) = offer(&engine);
        assert!(legal.abilities.contains(&(reader, 0)), "sixty are enough");
        assert!(!legal.abilities.contains(&(reader, 1)), "of sixty-one");
        activate(&mut engine, me(), reader, 0);
        settle(&mut engine, me());
    }
}

/// "Whenever you attack with creatures with total power [n] or greater for the
/// first time each turn": the declaration's creatures together (CR 508.3a), a
/// smaller attack before it does not count, a second big one in the turn does
/// not trigger, whether or not the permanent was there for the first.
#[test]
fn the_first_big_attack_of_a_turn_triggers_once() {
    use baylee_core::ids::Defender;
    static WORM: &[AbilityDef] = &[triggered!(
        Trigger::FirstAttackWithTotalPower(5),
        &[Effect::gain_life(1)]
    )];
    static AGAIN: &[AbilityDef] = &[free(
        &[Effect::AdditionalCombatPhase {
            followed_by_main_phase: false,
        }],
        None,
    )];
    let quick = KeywordSet::HASTE.union(KeywordSet::VIGILANCE);
    let cards = vec![
        card(
            HOST,
            creature_face("Desert Thing", "{0}", 0, 5),
            KeywordSet::EMPTY,
            WORM,
        ),
        card(OX, creature_face("Big", "{0}", 4, 4), quick, &[]),
        card(HELM, creature_face("Small", "{0}", 1, 1), quick, &[]),
        card(
            WALKER,
            creature_face("Bugler", "{0}", 0, 1),
            KeywordSet::EMPTY,
            AGAIN,
        ),
    ];
    let start = || {
        bench_now(
            9857,
            cards.clone(),
            [Seat::with(&[HOST, OX, HELM, WALKER]), Seat::default()],
        )
    };
    let attack = |e: &mut Bench, with: &[ObjectId]| {
        walk_until(
            e,
            |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
        );
        let attackers = with
            .iter()
            .map(|id| (*id, Defender::Player(them())))
            .collect();
        e.apply(me(), PlayerAction::DeclareAttackers { attackers })
            .expect("a legal attack");
        settle(e, me());
    };
    let mut engine = start();
    let on_table = |e: &Bench, card| the(e, ZoneLocation::Battlefield, card);
    let (big, small) = (on_table(&engine, OX), on_table(&engine, HELM));
    to_main(&mut engine, me());
    // Three combats this turn.
    for _ in 0..2 {
        let bugler = on_table(&engine, WALKER);
        activate(&mut engine, me(), bugler, 0);
        settle(&mut engine, me());
    }
    let life_at = life(&engine, me());
    attack(&mut engine, &[big]);
    assert_eq!(life(&engine, me()), life_at, "four is not enough");
    attack(&mut engine, &[big, small]);
    assert_eq!(life(&engine, me()), life_at + 1, "five together are");
    attack(&mut engine, &[big, small]);
    assert_eq!(life(&engine, me()), life_at + 1, "the second big attack");
}

/// "[0]: … Activate only if there are [n] or more loyalty counters among Jaces
/// you control" (CR 602.5b): asked as it is activated, of every such
/// planeswalker together, and beside the limits every loyalty ability has.
#[test]
fn a_loyalty_ability_waits_for_its_condition() {
    use baylee_cards_dsl::{Condition, PlayerRel, loyalty};
    static WALKERS: Filter = Filter::HasType(TypeSet::PLANESWALKER);
    static LAST: &[AbilityDef] = &[loyalty!(
        0,
        &[
            Effect::ActivateOnlyIf {
                condition: Condition::AmountAtLeast(
                    Amount::TotalCountersAmong {
                        filter: &WALKERS,
                        controller: Some(PlayerRel::You),
                        kind: Some(CounterKind::Loyalty),
                        exclude_source: false,
                    },
                    7
                ),
            },
            Effect::gain_life(3),
        ]
    )];
    let walker = |name| FaceDef {
        loyalty: Some(3),
        ..face(name, "{0}", TypeSet::PLANESWALKER)
    };
    let cards = vec![
        card(WALKER, walker("Sculptor"), KeywordSet::EMPTY, LAST),
        card(ORDINARY, walker("Friend"), KeywordSet::EMPTY, &[]),
    ];
    let mut engine = bench_now(
        9858,
        cards,
        [Seat::with(&[WALKER, ORDINARY]), Seat::with(&[ORDINARY])],
    );
    to_main(&mut engine, me());
    let sculptor = the(&engine, ZoneLocation::Battlefield, WALKER);
    let friend = *objects(&engine, ZoneLocation::Battlefield, ORDINARY)
        .iter()
        .find(|&&id| engine.state().object(id).unwrap().controller == me())
        .unwrap();
    let action = PlayerAction::ActivateAbility {
        source: sculptor,
        ability_index: 0,
    };
    // Three and three of yours; the opponent's three are none of them.
    let (_, legal) = offer(&engine);
    assert!(!legal.abilities.contains(&(sculptor, 0)));
    assert!(engine.apply(me(), action.clone()).is_err());

    engine
        .dev_state_mut(me())
        .expect("dev commands")
        .object_mut(friend)
        .unwrap()
        .counters
        .set(CounterKind::Loyalty, 4);
    engine.refresh_offer();
    let before = life(&engine, me());
    engine
        .apply(me(), action.clone())
        .expect("seven among them");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 3);
    assert!(
        engine.apply(me(), action).is_err(),
        "once a turn (CR 606.3)"
    );
}
