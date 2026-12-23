//! What a condition asks of the turn so far: which sources dealt damage to
//! whom, where cards were played from, how many dilemmas were faced; and
//! which player controls the most or none of something, and prime numbers.

use super::*;
use baylee_cards_dsl::{
    Amount, Condition, DealtTo, Filter, ModeCount, Modifier, PlayedFrom, PlayerRel, SpellMode,
    StepKind, TargetSpec, Trigger, TurnDeed, activated, spell, static_ability, triggered,
};

const WATCH: u32 = 99_780;
const DEVICE: u32 = 99_781;
const BEAR: u32 = 99_782;
const FLASH: u32 = 99_783;
const PLAIN: u32 = 99_784;
const FIELD: u32 = 99_785;
const PICK: u32 = 99_786;

/// Pays its controller at every end step where `condition` holds.
macro_rules! at_the_end {
    ($($condition:expr => $life:expr),+ $(,)?) => {
        &[$(triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::EachPlayer,
            },
            &[Effect::gain_life($life)],
            condition = Some($condition)
        )),+]
    };
}

fn enchantment(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        WATCH,
        face("Watcher", "{2}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        abilities,
    )
}

static STING: &[AbilityDef] = &[free(
    &[Effect::DealDamage {
        amount: Amount::Fixed(3),
        target: TargetSpec::AnyTarget,
    }],
    Some(TargetReq::one(TargetSpec::AnyTarget)),
)];

fn device() -> &'static CardDef {
    card(
        DEVICE,
        face("Test sting", "{0}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        STING,
    )
}

fn bear() -> &'static CardDef {
    card(
        BEAR,
        creature_face("Test bear", "{0}", 2, 2),
        KeywordSet::EMPTY,
        &[],
    )
}

fn sting(engine: &mut Bench, source: ObjectId, objects: &[ObjectId], players: &[PlayerId]) {
    activate(engine, me(), source, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: objects.to_vec(),
                players: players.to_vec(),
            },
        )
        .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
    settle(engine, me());
}

// ---------------------------------------------------------------- damage

static DAMAGE: &[AbilityDef] = at_the_end![
    Condition::DamageDealtThisTurn {
        by: &Filter::ControlledBy(PlayerRel::You),
        to: DealtTo::Anything,
        combat: None,
        sources: 2,
        each: 1,
    } => 1,
    Condition::DamageDealtThisTurn {
        by: &Filter::ARTIFACT,
        to: DealtTo::Permanent(&Filter::CREATURE),
        combat: None,
        sources: 1,
        each: 1,
    } => 10,
    Condition::DamageDealtThisTurn {
        by: &Filter::CREATURE,
        to: DealtTo::Player(PlayerRel::EachPlayer),
        combat: Some(true),
        sources: 1,
        each: 1,
    } => 100,
];
static ONE_BIG_SOURCE: &[AbilityDef] = at_the_end![
    Condition::DamageDealtThisTurn {
        by: &Filter::ControlledByYou,
        to: DealtTo::Anything,
        combat: None,
        sources: 1,
        each: 5,
    } => 1,
];

#[test]
fn what_one_source_dealt_in_all_is_added_up_and_two_sources_are_not() {
    for (used, paid) in [(&[0, 1][..], 0), (&[0, 0], 1)] {
        let mut engine = bench_now(
            99_789,
            vec![enchantment(ONE_BIG_SOURCE), device()],
            [Seat::with(&[WATCH, DEVICE, DEVICE]), Seat::default()],
        );
        to_main(&mut engine, me());
        let devices = objects(&engine, ZoneLocation::Battlefield, DEVICE);
        for &index in used {
            sting(&mut engine, devices[index], &[], &[them()]);
        }
        to_main(&mut engine, them());
        assert_eq!(life(&engine, me()), 20 + paid, "{used:?}");
    }
}

#[test]
fn damage_is_counted_by_its_different_sources_and_by_what_was_dealt_it() {
    let mut engine = bench_now(
        99_780,
        vec![enchantment(DAMAGE), device(), bear()],
        [Seat::with(&[WATCH, DEVICE, DEVICE]), Seat::with(&[BEAR])],
    );
    to_main(&mut engine, me());
    let devices = objects(&engine, ZoneLocation::Battlefield, DEVICE);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    sting(&mut engine, devices[0], &[], &[them()]);
    sting(&mut engine, devices[0], &[], &[them()]);
    to_main(&mut engine, them());
    assert_eq!(
        life(&engine, me()),
        20,
        "one source, twice, and no creature"
    );
    // The creature dies of it, and was dealt it all the same. Its own side
    // attacks first.
    attack_with(&mut engine, them(), bear);
    to_main(&mut engine, me());
    assert_eq!(life(&engine, me()), 20 - 2 + 100);
    sting(&mut engine, devices[0], &[bear], &[]);
    assert!(objects(&engine, ZoneLocation::Battlefield, BEAR).is_empty());
    sting(&mut engine, devices[1], &[], &[them()]);
    to_main(&mut engine, them());
    assert_eq!(life(&engine, me()), 118 + 1 + 10);
}

fn attack_with(engine: &mut Bench, seat: PlayerId, attacker: ObjectId) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == seat),
    );
    engine
        .apply(
            seat,
            PlayerAction::DeclareAttackers {
                attackers: vec![(attacker, baylee_core::ids::Defender::Player(me()))],
            },
        )
        .expect("a legal attack");
}

// ----------------------------------------------------------- played from

static PLAYED: &[AbilityDef] = &[
    triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::EachPlayer,
        },
        &[Effect::gain_life(1)],
        condition = Some(Condition::PlayedThisTurnFrom(
            PlayedFrom::AnywhereButYourHand
        ))
    ),
    triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::EachPlayer,
        },
        &[Effect::gain_life(10)],
        condition = Some(Condition::PlayedThisTurnFrom(PlayedFrom::Exile))
    ),
    static_ability!(
        Filter::HasType(TypeSet::LAND),
        Modifier::PlayLandsFromGraveyard
    ),
];

static RITE: &[AbilityDef] = &[spell!(NO_LIFE)];
const NO_LIFE: &[Effect] = &[Effect::gain_life(0)];
const EITHER_WAY: SpellMode = SpellMode {
    effects: NO_LIFE,
    targets: None,
    second_targets: None,
    cost_override: None,
    additional_cost: None,
};

fn sorcery(index: u32, flashback: bool) -> &'static CardDef {
    card(
        index,
        FaceDef {
            flashback: flashback.then_some(baylee_core::mana!("{0}")),
            ..face("Test rite", "{0}", TypeSet::SORCERY)
        },
        KeywordSet::EMPTY,
        RITE,
    )
}

fn field() -> &'static CardDef {
    card(
        FIELD,
        face("Test field", "", TypeSet::LAND),
        KeywordSet::EMPTY,
        &[],
    )
}

fn refresh_offer(engine: &mut Bench) {
    if let Pending::Priority { player, .. } = engine.pending().clone() {
        engine.pending = Pending::Priority {
            player,
            legal: Box::new(engine.compute_legal(player)),
        };
    }
}

fn cast(engine: &mut Bench, from: ZoneLocation, index: u32) {
    let spell = objects(engine, from, index)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: spell })
        .expect("the spell can be cast");
    settle(engine, me());
}

#[test]
fn a_card_played_from_the_graveyard_was_not_played_from_the_hand() {
    let mut engine = bench_now(
        99_781,
        vec![
            enchantment(PLAYED),
            sorcery(FLASH, true),
            sorcery(PLAIN, false),
            field(),
        ],
        [
            Seat::with(&[WATCH]).holding(&[FLASH, PLAIN, FIELD]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    cast(&mut engine, ZoneLocation::Hand(me()), FLASH);
    cast(&mut engine, ZoneLocation::Hand(me()), PLAIN);
    let land = objects(&engine, ZoneLocation::Hand(me()), FIELD)[0];
    engine
        .apply(me(), PlayerAction::PlayLand { card: land })
        .expect("a land can be played");
    to_main(&mut engine, them());
    assert_eq!(life(&engine, me()), 20);
    to_main(&mut engine, me());
    let before = engine.state().snapshot_hash();
    cast(&mut engine, ZoneLocation::Graveyard(me()), FLASH);
    assert_ne!(before, engine.state().snapshot_hash());
    to_main(&mut engine, them());
    assert_eq!(
        life(&engine, me()),
        21,
        "from the graveyard, not from exile"
    );
    to_main(&mut engine, me());
    to_main(&mut engine, them());
    assert_eq!(life(&engine, me()), 21, "and only on that turn");
}

#[test]
fn a_land_played_from_the_graveyard_counts_too_and_who_asks_not_keeps_nothing() {
    for asks in [true, false] {
        let mut engine = bench_now(
            99_782,
            vec![
                enchantment(if asks { PLAYED } else { &PLAYED[2..] }),
                field(),
                sorcery(PLAIN, false),
            ],
            [
                Seat::with(&[WATCH]).holding(&[PLAIN, FIELD]),
                Seat::default(),
            ],
        );
        to_main(&mut engine, me());
        cast(&mut engine, ZoneLocation::Hand(me()), PLAIN);
        let land = objects(&engine, ZoneLocation::Hand(me()), FIELD)[0];
        engine
            .state
            .move_object(
                land,
                ZoneLocation::Graveyard(me()),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            )
            .expect("into the graveyard");
        refresh_offer(&mut engine);
        engine
            .apply(me(), PlayerAction::PlayLand { card: land })
            .expect("a land can be played from the graveyard");
        let kept = engine.state().per_turn.cards_played.0.items.len();
        assert_eq!(kept, if asks { 2 } else { 0 });
        to_main(&mut engine, them());
        assert_eq!(life(&engine, me()), if asks { 21 } else { 20 });
    }
}

// ------------------------------------------------- the most, none, primes

static COUNTED: &[AbilityDef] = &[
    triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::EachPlayer,
        },
        &[Effect::LoseLife {
            amount: Amount::Fixed(1),
            target: PlayerRel::ActivePlayer,
        }],
        condition = Some(Condition::ControlsMoreThanEachOther {
            who: PlayerRel::ActivePlayer,
            filter: &Filter::CREATURE,
        })
    ),
    triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::You,
        },
        &[Effect::gain_life(10)],
        condition = Some(Condition::APlayerControlsAtMost(&Filter::CREATURE, 0))
    ),
    triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::You,
        },
        &[Effect::gain_life(100)],
        condition = Some(Condition::AmountIsPrime(Amount::ControlledCount {
            who: PlayerRel::You,
            filter: &Filter::CREATURE,
        }))
    ),
];

#[test]
fn the_most_none_and_a_prime_number_are_counted() {
    let bears = |n: usize| -> &'static [u32] { &[BEAR; 4][..n] };
    // The creatures of three players, who loses life at their upkeep, and
    // what my end step pays: 10 for a player with none, 100 for a prime
    // number of mine.
    for (counts, most, paid) in [
        ([2, 1, 1], Some(0), 100),
        ([3, 3, 1], None, 100),
        ([4, 1, 1], Some(0), 0),
        ([1, 1, 0], None, 10),
        ([0, 3, 2], Some(1), 10),
        ([0, 0, 0], None, 10),
    ] {
        let seat = |n: usize| Seat::with(bears(n));
        let mut mine = vec![WATCH];
        mine.extend_from_slice(bears(counts[0]));
        let mut engine = bench_now(
            99_783,
            vec![enchantment(COUNTED), bear()],
            [Seat::with(&mine), seat(counts[1]), seat(counts[2])],
        );
        to_main(&mut engine, PlayerId::new(1));
        to_main(&mut engine, PlayerId::new(2));
        to_main(&mut engine, me());
        for player in 0..3 {
            // My second upkeep is over, the others have had one.
            let upkeeps = if player == 0 { 2 } else { 1 };
            let lost = i32::from(most == Some(usize::from(player))) * upkeeps;
            let gained = if player == 0 { paid } else { 0 };
            assert_eq!(
                life(&engine, PlayerId::new(player)),
                20 - lost + gained,
                "{counts:?}, seat {player}"
            );
        }
    }
}

#[test]
fn prime_numbers() {
    let primes: Vec<u32> = (0..32)
        .filter(|&n| crate::eval::turn_facts::is_prime(n))
        .collect();
    assert_eq!(primes, [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31]);
}

// -------------------------------------------------------------- dilemmas

static PAID_PER_DILEMMA: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::End,
        whose: PlayerRel::You,
    },
    &[Effect::GainLife {
        amount: Amount::DilemmasFacedThisTurn(PlayerRel::You)
    }],
)];

static EITHER: &[AbilityDef] = &[AbilityDef::Modal {
    modes: &[EITHER_WAY, EITHER_WAY],
    choose: ModeCount::ONE,
    can_repeat_modes: false,
}];

#[test]
fn each_dilemma_of_the_turn_is_counted_once() {
    let mut engine = bench_now(
        99_784,
        vec![
            enchantment(PAID_PER_DILEMMA),
            card(
                PICK,
                face("Test choice", "{0}", TypeSet::INSTANT),
                KeywordSet::EMPTY,
                EITHER,
            ),
        ],
        [
            Seat::with(&[WATCH]).holding(&[PICK, PICK, PICK]),
            Seat::default().holding(&[PICK]),
        ],
    );
    to_main(&mut engine, me());
    for _ in 0..2 {
        cast_choice(&mut engine, me());
    }
    cast_choice(&mut engine, them());
    to_main(&mut engine, them());
    assert_eq!(life(&engine, me()), 22, "yours, not theirs");
    to_main(&mut engine, me());
    to_main(&mut engine, them());
    assert_eq!(life(&engine, me()), 22, "a new turn starts at none");
}

fn cast_choice(engine: &mut Bench, seat: PlayerId) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
    );
    let spell = objects(engine, ZoneLocation::Hand(seat), PICK)[0];
    engine
        .apply(seat, PlayerAction::CastSpell { card: spell })
        .expect("the spell can be cast");
    engine
        .apply(seat, PlayerAction::ChooseMode(0))
        .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
    settle(engine, seat);
}

// ---------------------------------------------------------- turn deeds

const HARDY: u32 = 99_787;

static DEEDS: &[AbilityDef] = &[
    triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::EachPlayer,
        },
        &[Effect::gain_life(1)],
        condition = Some(Condition::AmountAtLeast(
            Amount::TurnDeeds(TurnDeed::OpponentsPermanentDealtExcess),
            1
        ))
    ),
    triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::EachPlayer,
        },
        &[Effect::gain_life(10)],
        condition = Some(Condition::AmountAtLeast(
            Amount::TurnDeeds(TurnDeed::OtherCreatureEnteredLastTurn),
            1
        ))
    ),
];

#[test]
fn excess_damage_is_a_deed_of_the_turn_and_only_an_opponents_creature_counts() {
    let mut engine = bench_now(
        99_787,
        vec![enchantment(DEEDS), device(), bear()],
        [
            Seat::with(&[WATCH, DEVICE, BEAR]),
            Seat::with(&[BEAR, BEAR]),
        ],
    );
    to_main(&mut engine, me());
    let device = the(&engine, ZoneLocation::Battlefield, DEVICE);
    let of = |engine: &Bench, seat: PlayerId| {
        objects(engine, ZoneLocation::Battlefield, BEAR)
            .into_iter()
            .find(|id| engine.state().object(*id).unwrap().controller == seat)
            .expect("a bear of theirs")
    };
    let mine = of(&engine, me());
    sting(&mut engine, device, &[mine], &[]);
    to_main(&mut engine, them());
    assert_eq!(life(&engine, me()), 20, "three to my own bear");
    let theirs = of(&engine, them());
    settle(&mut engine, me());
    sting(&mut engine, device, &[theirs], &[]);
    to_main(&mut engine, me());
    assert_eq!(life(&engine, me()), 21);
    to_main(&mut engine, them());
    assert_eq!(life(&engine, me()), 21, "that was last turn");
}

#[test]
fn a_creature_that_entered_last_turn_is_asked_about_on_the_next_one_only() {
    let mut engine = bench_now(
        99_788,
        vec![enchantment(DEEDS), bear()],
        [
            Seat::with(&[WATCH]).holding(&[BEAR]),
            Seat::default().holding(&[BEAR]),
        ],
    );
    to_main(&mut engine, me());
    cast(&mut engine, ZoneLocation::Hand(me()), BEAR);
    assert_eq!(life(&engine, me()), 20);
    to_main(&mut engine, them());
    assert_eq!(life(&engine, me()), 30);
    let spell = the(&engine, ZoneLocation::Hand(them()), BEAR);
    engine
        .apply(them(), PlayerAction::CastSpell { card: spell })
        .expect("the spell can be cast");
    settle(&mut engine, them());
    to_main(&mut engine, me());
    assert_eq!(life(&engine, me()), 30, "theirs, and mine is a turn older");
}

static HARDY_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::StepBegin {
        step: StepKind::End,
        whose: PlayerRel::EachPlayer,
    },
    &[Effect::GainLife {
        amount: Amount::TurnDeeds(TurnDeed::ItRegenerated),
    }],
)];

#[test]
fn a_creature_counts_how_often_it_regenerated() {
    let mut engine = bench_now(
        99_789,
        vec![
            card(
                HARDY,
                creature_face("Hardy test", "{0}", 2, 2),
                KeywordSet::EMPTY,
                HARDY_ABILITIES,
            ),
            device(),
        ],
        [Seat::with(&[HARDY, DEVICE]), Seat::default()],
    );
    to_main(&mut engine, me());
    let hardy = the(&engine, ZoneLocation::Battlefield, HARDY);
    let device = the(&engine, ZoneLocation::Battlefield, DEVICE);
    engine
        .state
        .object_mut(hardy)
        .expect("it is there")
        .regeneration_shields = 3;
    sting(&mut engine, device, &[hardy], &[]);
    sting(&mut engine, device, &[hardy], &[]);
    to_main(&mut engine, them());
    assert_eq!(life(&engine, me()), 22);
    to_main(&mut engine, me());
    assert_eq!(life(&engine, me()), 22, "not on the turn after");
}

static THANKS: &[AbilityDef] = &[
    triggered!(
        Trigger::StepBegin {
            step: StepKind::End,
            whose: PlayerRel::EachPlayer,
        },
        &[Effect::gain_life(100)],
        condition = Some(Condition::AmountAtLeast(Amount::TeamLifeGainedThisTurn, 1))
    ),
    activated!(Cost::FREE, &[Effect::gain_life(1)]),
];

#[test]
fn life_the_team_gained_is_not_an_opponents() {
    let mut engine = bench_now(
        99_790,
        vec![enchantment(THANKS)],
        [Seat::with(&[WATCH]), Seat::with(&[WATCH])],
    );
    to_main(&mut engine, me());
    let watch = objects(&engine, ZoneLocation::Battlefield, WATCH)
        .into_iter()
        .find(|id| engine.state().object(*id).unwrap().controller == me())
        .expect("mine");
    activate(&mut engine, me(), watch, 1);
    settle(&mut engine, me());
    to_main(&mut engine, them());
    assert_eq!(life(&engine, me()), 121);
    assert_eq!(life(&engine, them()), 20);
}
