//! What a resolution did, counted by a later sentence of it
//! (`ThisWay::Drawn`, `ThisWay::CountersPut`), "each of those creatures" of
//! one damage event (`Trigger::GroupDealsCombatDamageToPlayer`), "for the
//! first time each turn" (`Trigger::DealtDamageFirstTimeEachTurn`), and
//! another counter of a kind the target has (`Effect::PutCounterChoice`
//! without kinds of its own).

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, CounterKind, Filter, Modifier, PlayerRel, ReflexiveWhen, ReplacementRule,
    TargetSpec, ThisWay, Trigger, TriggerRemember, ZoneSel, activated, static_ability, triggered,
};
use baylee_core::ids::Defender;

const LEDGER: u32 = 99_800;
const DREDGER: u32 = 99_801;
const SCALES: u32 = 99_802;
const SWARM: u32 = 99_803;
const HERO: u32 = 99_804;
const BEAR: u32 = 99_805;
const WASP: u32 = 99_806;
const BRUTE: u32 = 99_807;
const MIDDLING: u32 = 99_808;
const DEAR: u32 = 99_809;
const BELL: u32 = 99_810;

const A_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const PUT: ThisWay = ThisWay::CountersPut(CounterKind::P1P1);

const DRAW_AND_PAY: u32 = 0;
const WHEN_YOU_DO: u32 = 1;
const WHEN_YOU_DO_TWICE: u32 = 2;
const POKE: u32 = 3;
const ANOTHER: u32 = 4;
const TIME_COUNTER: u32 = 5;
const FOOL: u32 = 6;
const ON_TOP: u32 = 7;
const HEAL: u32 = 8;
const BLEED: u32 = 9;

const fn when_you_do(condition: Option<&'static Condition>, life: &'static [Effect]) -> Effect {
    Effect::ReflexiveTrigger {
        when: ReflexiveWhen::ThisWay(PUT),
        once: true,
        condition,
        targets: None,
        remember: TriggerRemember::None,
        effects: life,
    }
}

const ONE_COUNTER: Effect = Effect::AddCounter {
    kind: CounterKind::P1P1,
    amount: Amount::Fixed(1),
};

static LEDGERS: &[AbilityDef] = &[
    // "Draw two cards. You lose life equal to the number of cards drawn this
    // way."
    activated!(
        Cost::FREE,
        &[
            Effect::draw(2),
            Effect::LoseLife {
                amount: Amount::ThisWay(ThisWay::Drawn),
                target: PlayerRel::You,
            },
        ]
    ),
    // "Put a +1/+1 counter on up to one target creature. When you do, you
    // gain life equal to the number of counters put this way."
    activated!(
        Cost::FREE,
        &[
            ONE_COUNTER,
            when_you_do(
                None,
                &[Effect::GainLife {
                    amount: Amount::EventAmount
                }]
            ),
        ],
        targets = Some(TargetReq::up_to_one(A_CREATURE))
    ),
    // The same, "if you put two or more".
    activated!(
        Cost::FREE,
        &[
            ONE_COUNTER,
            when_you_do(
                Some(&Condition::AmountAtLeast(Amount::ThisWay(PUT), 2)),
                &[Effect::gain_life(5)]
            ),
        ],
        targets = Some(TargetReq::up_to_one(A_CREATURE))
    ),
    activated!(
        Cost::FREE,
        &[Effect::DealDamage {
            amount: Amount::Fixed(1),
            target: A_CREATURE,
        }],
        target = Some(A_CREATURE)
    ),
    // "Choose a counter on target creature. Put another counter of that kind
    // on it."
    activated!(
        Cost::FREE,
        &[Effect::PutCounterChoice {
            target: A_CREATURE,
            choices: &[],
            amount: Amount::Fixed(1),
        }],
        target = Some(A_CREATURE)
    ),
    activated!(
        Cost::FREE,
        &[Effect::AddCounter {
            kind: CounterKind::Time,
            amount: Amount::Fixed(1),
        }],
        target = Some(A_CREATURE)
    ),
    // "Each player reveals the top card of their library, then draws a card.
    // This deals damage to a random opponent equal to the greatest mana value
    // among cards revealed this way."
    activated!(
        Cost::FREE,
        &[
            Effect::ForEachPlayer {
                players: PlayerRel::EachPlayer,
                effects: &[Effect::RevealTop {
                    player: PlayerRel::EventPlayer,
                    count: Amount::Fixed(1),
                    filter: &Filter::Any,
                    if_matches: &[],
                    otherwise: &[],
                }],
            },
            Effect::DrawCardsFor {
                amount: Amount::Fixed(1),
                who: PlayerRel::EachPlayer,
            },
            Effect::ChoosePlayerAtRandom {
                among: PlayerRel::EachOpponent,
            },
            Effect::DealDamage {
                amount: Amount::ThisWay(ThisWay::GreatestRevealedManaValue),
                target: TargetSpec::Player(PlayerRel::Chosen),
            },
        ]
    ),
    activated!(
        Cost::FREE,
        &[Effect::PutTargetOnTopOfLibrary],
        target = Some(A_CREATURE)
    ),
    // Two gains in one resolution.
    activated!(Cost::FREE, &[Effect::gain_life(3), Effect::gain_life(1)]),
    activated!(
        Cost::FREE,
        &[Effect::LoseLife {
            amount: Amount::Fixed(1),
            target: PlayerRel::EachPlayer,
        }]
    ),
];
static DREDGERS: &[AbilityDef] = &[
    AbilityDef::Replacement(ReplacementRule::Dredge(2)),
    activated!(Cost::FREE, &[Effect::SacrificeSelf]),
];
static MORE: &[AbilityDef] = &[AbilityDef::Replacement(
    ReplacementRule::ModifyCounterPlacement {
        object_filter: &Filter::YOUR_CREATURE,
        kind: Some(CounterKind::P1P1),
        placer: None,
        effect_only: false,
        op: baylee_cards_dsl::CounterReplaceOp::Add(1),
    },
)];
/// "Whenever one or more creatures you control deal combat damage to a
/// player, put a +1/+1 counter on each of those creatures. You gain 1 life."
static SWARMS: &[AbilityDef] = &[triggered!(
    Trigger::GroupDealsCombatDamageToPlayer(&Filter::YOUR_CREATURE),
    &[
        Effect::RepeatEachObject {
            zone: ZoneSel::Battlefield,
            filter: &Filter::Any,
            only_found: true,
            then: &[Effect::AddCounterFilter {
                filter: &Filter::Reference,
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1),
            }],
        },
        Effect::gain_life(1),
    ]
)];
/// "Whenever this creature is dealt damage for the first time each turn, put
/// that many +1/+1 counters on it."
static HEROES: &[AbilityDef] = &[triggered!(
    Trigger::DealtDamageFirstTimeEachTurn(&Filter::This),
    &[Effect::AddCounterSource {
        kind: CounterKind::P1P1,
        amount: Amount::EventAmount,
    }]
)];

/// "Whenever you gain life for the first time each turn, put that many
/// charge counters on this", and with oil counters "whenever an opponent
/// loses life for the first time each turn".
static BELLS: &[AbilityDef] = &[
    triggered!(
        Trigger::LifeFirstTimeEachTurn {
            who: PlayerRel::You,
            loses: false,
        },
        &[Effect::AddCounterSource {
            kind: CounterKind::Charge,
            amount: Amount::EventAmount,
        }]
    ),
    triggered!(
        Trigger::LifeFirstTimeEachTurn {
            who: PlayerRel::EachOpponent,
            loses: true,
        },
        &[Effect::AddCounterSource {
            kind: CounterKind::Time,
            amount: Amount::EventAmount,
        }]
    ),
];

fn board(seed: u64, mine: &[u32], theirs: &[u32]) -> Bench {
    let none = KeywordSet::EMPTY;
    let cards = vec![
        card(
            LEDGER,
            face("Ledger", "{0}", TypeSet::ARTIFACT),
            none,
            LEDGERS,
        ),
        card(
            DREDGER,
            creature_face("Dredger", "{0}", 1, 1),
            none,
            DREDGERS,
        ),
        card(
            SCALES,
            face("Scales", "{0}", TypeSet::ENCHANTMENT),
            none,
            MORE,
        ),
        card(
            SWARM,
            face("Swarm", "{0}", TypeSet::ENCHANTMENT),
            none,
            SWARMS,
        ),
        card(
            HERO,
            creature_face("Hero", "{0}", 1, 9),
            KeywordSet::HASTE,
            HEROES,
        ),
        card(
            BEAR,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::HASTE,
            &[],
        ),
        card(
            WASP,
            creature_face("Wasp", "{0}", 1, 1),
            KeywordSet::HASTE.union(KeywordSet::DOUBLE_STRIKE),
            &[],
        ),
        card(BRUTE, creature_face("Brute", "{0}", 2, 5), none, &[]),
        card(BELL, face("Bell", "{0}", TypeSet::ARTIFACT), none, BELLS),
        card(MIDDLING, creature_face("Ox", "{3}", 2, 2), none, &[]),
        card(DEAR, creature_face("Titan", "{7}", 7, 7), none, &[]),
    ];
    let mut engine = bench(seed, cards, [Seat::with(mine), Seat::with(theirs)]);
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

/// Uses the Ledger's `ability` on `targets` and lets everything resolve.
fn ledger(engine: &mut Bench, ability: u32, targets: &[ObjectId]) {
    start(engine, ability, Some(targets));
    settle(engine, me());
}

fn start(engine: &mut Bench, ability: u32, targets: Option<&[ObjectId]>) {
    let ledger = on_board(engine, LEDGER);
    activate(engine, me(), ledger, ability);
    if let Some(objects) = targets {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: objects.to_vec(),
                    players: vec![],
                },
            )
            .expect("legal targets");
    }
}

fn counters(engine: &Bench, object: ObjectId, kind: CounterKind) -> u16 {
    engine
        .state()
        .object(object)
        .expect("still there")
        .counters
        .get(kind)
}

fn attack_and_block(engine: &mut Bench, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    let attackers = attackers
        .iter()
        .map(|&a| (a, Defender::Player(them())))
        .collect();
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .expect("a legal attack");
    if !blocks.is_empty() {
        walk_until(engine, |e| {
            matches!(e.pending(), Pending::ChooseBlockers { .. })
        });
        engine
            .apply(
                them(),
                PlayerAction::DeclareBlockers {
                    blockers: blocks.to_vec(),
                },
            )
            .expect("a legal block");
    }
    walk_until(engine, |e| {
        holds_priority_in(e, me(), crate::turn::Step::End)
    });
}

#[test]
fn the_cards_drawn_this_way_are_the_ones_really_drawn() {
    let mut engine = board(800, &[LEDGER], &[]);
    start(&mut engine, DRAW_AND_PAY, None);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 18);

    // One of the two draws becomes a dredge, which draws nothing.
    let mut engine = board(801, &[LEDGER, DREDGER], &[]);
    let dredger = on_board(&engine, DREDGER);
    activate(&mut engine, me(), dredger, 1);
    settle(&mut engine, me());
    start(&mut engine, DRAW_AND_PAY, None);
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: vec![dredger],
            },
        )
        .expect("dredge");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 19);
}

/// The greatest and no sum, whoever revealed it, and of the cards as they
/// are after they were drawn.
#[test]
fn the_greatest_mana_value_among_the_revealed_cards() {
    for (mine, theirs, left) in [(MIDDLING, DEAR, 13), (DEAR, MIDDLING, 13), (BEAR, BEAR, 20)] {
        let mut engine = board(808, &[LEDGER, mine], &[theirs]);
        for creature in objects(&engine, ZoneLocation::Battlefield, mine)
            .into_iter()
            .chain(objects(&engine, ZoneLocation::Battlefield, theirs))
            .collect::<std::collections::BTreeSet<_>>()
        {
            ledger(&mut engine, ON_TOP, &[creature]);
        }
        start(&mut engine, FOOL, None);
        settle(&mut engine, me());
        assert_eq!(life(&engine, them()), left);
        assert_eq!(life(&engine, me()), 20);
    }
}

/// "When you do" waits for a counter really put, once, and counts what the
/// replacement effects made of it (CR 603.12, CR 614.16).
#[test]
fn when_you_do_follows_a_counter_really_put() {
    let mut engine = board(802, &[LEDGER, BEAR], &[]);
    let bear = on_board(&engine, BEAR);
    ledger(&mut engine, WHEN_YOU_DO, &[]);
    assert_eq!(life(&engine, me()), 20, "no counter, no trigger");
    ledger(&mut engine, WHEN_YOU_DO, &[bear]);
    assert_eq!(life(&engine, me()), 21);
    ledger(&mut engine, WHEN_YOU_DO_TWICE, &[bear]);
    assert_eq!(life(&engine, me()), 21, "one is not two");

    let mut engine = board(803, &[LEDGER, BEAR, SCALES], &[]);
    let bear = on_board(&engine, BEAR);
    ledger(&mut engine, WHEN_YOU_DO, &[bear]);
    assert_eq!(
        (
            counters(&engine, bear, CounterKind::P1P1),
            life(&engine, me())
        ),
        (2, 22),
        "one trigger that knows of both"
    );
    ledger(&mut engine, WHEN_YOU_DO_TWICE, &[bear]);
    assert_eq!(life(&engine, me()), 27);
}

/// Each creature that dealt the damage and none that did not; with first
/// strike there are two events, each with its own creatures.
#[test]
fn each_of_those_creatures_gets_a_counter() {
    let mut engine = board(804, &[SWARM, BEAR, WASP, HERO], &[BRUTE]);
    let [bear, wasp, hero] = [BEAR, WASP, HERO].map(|index| on_board(&engine, index));
    let brute = on_board(&engine, BRUTE);
    attack_and_block(&mut engine, &[bear, wasp, hero], &[(brute, bear)]);
    let got = [bear, wasp, hero].map(|id| counters(&engine, id, CounterKind::P1P1));
    assert_eq!(got, [0, 2, 1], "the blocked bear dealt a player nothing");
    assert_eq!(life(&engine, me()), 22, "one trigger for each event");
}

/// The first damage of the turn and no later one; simultaneous damage is one
/// time, whoever deals it (CR 603.2c), and a new turn begins anew.
#[test]
fn the_first_damage_of_each_turn_counts_once() {
    let mut engine = board(805, &[LEDGER, HERO], &[BRUTE, BEAR]);
    let hero = on_board(&engine, HERO);
    ledger(&mut engine, POKE, &[hero]);
    assert_eq!(counters(&engine, hero, CounterKind::P1P1), 1);
    ledger(&mut engine, POKE, &[hero]);
    assert_eq!(counters(&engine, hero, CounterKind::P1P1), 1, "the second");
    let turn = engine.state().turn.number;
    walk_until(&mut engine, |e| {
        e.state().turn.number > turn && holds_priority_in(e, me(), crate::turn::Step::Upkeep)
    });
    ledger(&mut engine, POKE, &[hero]);
    assert_eq!(counters(&engine, hero, CounterKind::P1P1), 2, "a new turn");

    let mut engine = board(806, &[LEDGER, HERO], &[BRUTE, BEAR]);
    let [hero, brute, bear] = [HERO, BRUTE, BEAR].map(|index| on_board(&engine, index));
    attack_and_block(&mut engine, &[hero], &[(brute, hero), (bear, hero)]);
    assert_eq!(
        counters(&engine, hero, CounterKind::P1P1),
        4,
        "two and two at once"
    );
}

/// The kinds offered are the ones the target has; with one there is nothing
/// to choose, and with none nothing happens.
#[test]
fn another_counter_of_a_kind_it_has() {
    let mut engine = board(807, &[LEDGER, BEAR], &[]);
    let bear = on_board(&engine, BEAR);
    ledger(&mut engine, ANOTHER, &[bear]);
    assert!(
        engine
            .state()
            .object(bear)
            .is_some_and(|o| o.counters.is_empty())
    );
    ledger(&mut engine, TIME_COUNTER, &[bear]);
    ledger(&mut engine, WHEN_YOU_DO, &[bear]);
    start(&mut engine, ANOTHER, Some(&[bear]));
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCounterKind { .. })
    });
    let Pending::ChooseCounterKind { choices, .. } = engine.pending() else {
        unreachable!("walked to it");
    };
    let mut offered = choices.clone();
    offered.sort_by_key(|kind| format!("{kind:?}"));
    assert_eq!(offered, [CounterKind::P1P1, CounterKind::Time]);
    engine
        .apply(me(), PlayerAction::ChooseCounterKind(CounterKind::Time))
        .expect("one of them");
    settle(&mut engine, me());
    assert_eq!(
        (
            counters(&engine, bear, CounterKind::Time),
            counters(&engine, bear, CounterKind::P1P1)
        ),
        (2, 1)
    );
}

/// The first gain and the first loss of a turn, each player's own; a bell
/// that comes later knows of what it did not see.
#[test]
fn life_changes_for_the_first_time_each_turn() {
    let mut engine = board(809, &[LEDGER, BELL], &[]);
    let bell = on_board(&engine, BELL);
    let marks = |engine: &Bench| {
        (
            counters(engine, bell, CounterKind::Charge),
            counters(engine, bell, CounterKind::Time),
        )
    };
    let activation = |engine: &mut Bench, ability| {
        start(engine, ability, None);
        settle(engine, me());
    };
    activation(&mut engine, BLEED);
    assert_eq!(
        marks(&engine),
        (0, 1),
        "a loss is no gain, and mine not theirs"
    );
    activation(&mut engine, HEAL);
    assert_eq!(marks(&engine), (3, 1), "the first of the two");
    activation(&mut engine, HEAL);
    activation(&mut engine, BLEED);
    assert_eq!(marks(&engine), (3, 1), "not for the first time");
    let turn = engine.state().turn.number;
    walk_until(&mut engine, |e| {
        e.state().turn.number > turn && holds_priority_in(e, me(), crate::turn::Step::Upkeep)
    });
    activation(&mut engine, HEAL);
    activation(&mut engine, BLEED);
    assert_eq!(marks(&engine), (6, 2), "a new turn");
}

const LEVELER: u32 = 99_829;

/// "Each player's life total becomes the lowest life total among all
/// players", which is below zero where nobody loses for it: setting a life
/// total is what CR 107.1b excepts from "use 0 instead".
#[test]
fn a_life_total_below_zero_is_what_the_others_become() {
    static ABILITIES: &[AbilityDef] = &[
        static_ability!(Filter::Any, Modifier::PlayersCantLose),
        activated!(
            Cost::FREE,
            &[Effect::SetLifeTotal {
                who: PlayerRel::EachPlayer,
                amount: Amount::LifeTotal(PlayerRel::LeastLifeOrTied),
            }]
        ),
    ];
    for (lowest, all) in [(-3, -3), (0, 0), (4, 4)] {
        let leveler = card(
            LEVELER,
            face("Leveler", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            ABILITIES,
        );
        let mut engine = bench(
            838,
            vec![leveler],
            [Seat::with(&[LEVELER]), Seat::default().at(lowest)],
        );
        to_main(&mut engine, me());
        let leveler = the(&engine, ZoneLocation::Battlefield, LEVELER);
        activate(&mut engine, me(), leveler, 1);
        settle(&mut engine, me());
        let life: Vec<i32> = engine.state().players.iter().map(|p| p.life).collect();
        assert_eq!(life, [all, all]);
    }
}

const GATEKEEPER: u32 = 99_828;

/// "Put a +1/+1 counter on each creature target player controls": theirs and
/// nobody else's, whichever player is chosen.
#[test]
fn each_creature_of_the_chosen_player_gets_a_counter() {
    static ABILITIES: &[AbilityDef] = &[activated!(
        Cost::FREE,
        &[Effect::AddCounterFilter {
            filter: &Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]),
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
        target = Some(TargetSpec::AnyPlayer)
    )];
    for chosen in [me(), them()] {
        let none = KeywordSet::EMPTY;
        let gatekeeper = face("Gatekeeper", "{0}", TypeSet::ARTIFACT);
        let mut engine = bench(
            839,
            vec![
                card(GATEKEEPER, gatekeeper, none, ABILITIES),
                card(BEAR, creature_face("Bear", "{0}", 2, 2), none, &[]),
                card(WASP, creature_face("Wasp", "{0}", 1, 1), none, &[]),
            ],
            [Seat::with(&[GATEKEEPER, BEAR]), Seat::with(&[WASP])],
        );
        to_main(&mut engine, me());
        let gatekeeper = on_board(&engine, GATEKEEPER);
        activate(&mut engine, me(), gatekeeper, 0);
        let choice = PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![chosen],
        };
        engine.apply(me(), choice).expect("a player");
        settle(&mut engine, me());
        let on = |index| counters(&engine, on_board(&engine, index), CounterKind::P1P1);
        let mine = u16::from(chosen == me());
        assert_eq!((on(BEAR), on(WASP)), (mine, 1 - mine));
        let on_it = on_board(&engine, GATEKEEPER);
        assert_eq!(counters(&engine, on_it, CounterKind::P1P1), 0);
    }
}
