//! Triggers about single counters and counters put on together, cards
//! milled, attachments that come on and off, creatures that crew and saddle,
//! spells countered and copied, and what else a player or a permanent does.

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, KeywordAction, MilledOnce, PlayerRel, TargetSpec, Trigger, crew,
    saddle, spell, triggered,
};
use baylee_core::generated::subtypes::{artifact, creature};

const WATCH: u32 = 99_760;
const TOOL: u32 = 99_761;
const BEAR: u32 = 99_762;
const GEAR: u32 = 99_763;
const VEHICLE: u32 = 99_764;
const MOUNT: u32 = 99_765;
const SPELL: u32 = 99_766;
const COUNTER: u32 = 99_767;
const COPIER: u32 = 99_768;
const TURNER: u32 = 99_769;
const GROWER: u32 = 99_770;
const OGRE: u32 = 99_771;

const YOUR_CREATURE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::You)]);
const PLUS: CounterKind = CounterKind::PlusOnePlusOne;

fn watcher(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        WATCH,
        face("Watcher", "{2}", TypeSet::ENCHANTMENT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn tool(abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        TOOL,
        face("Tool", "{2}", TypeSet::ARTIFACT),
        KeywordSet::EMPTY,
        abilities,
    )
}

fn body(index: u32, size: i16) -> &'static CardDef {
    card(
        index,
        creature_face("Test body", "{0}", size, size),
        KeywordSet::EMPTY,
        &[],
    )
}

/// How often each of the first `N` abilities of `source` has triggered.
fn fired<const N: usize>(engine: &Bench, source: ObjectId) -> [usize; N] {
    let mut times = [0; N];
    for entry in engine.journal().entries() {
        if let crate::event::GameEvent::AbilityTriggered {
            source: from,
            ability_index,
            ..
        } = entry.event
            && from == source
        {
            times[usize::try_from(ability_index).expect("an index")] += 1;
        }
    }
    times
}

fn use_tool(engine: &mut Bench, seat: PlayerId, index: u32) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
    );
    let tool = objects(engine, ZoneLocation::Battlefield, TOOL)
        .into_iter()
        .find(|id| {
            engine
                .state()
                .object(*id)
                .is_some_and(|o| o.controller == seat)
        })
        .expect("a tool");
    activate(engine, seat, tool, index);
}

fn aim(engine: &mut Bench, seat: PlayerId, object: ObjectId) {
    engine
        .apply(
            seat,
            PlayerAction::ChooseTargets {
                objects: vec![object],
                players: vec![],
            },
        )
        .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
}

fn cast(engine: &mut Bench, seat: PlayerId, index: u32) -> ObjectId {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == seat),
    );
    let spell = objects(engine, ZoneLocation::Hand(seat), index)[0];
    engine
        .apply(seat, PlayerAction::CastSpell { card: spell })
        .expect("the spell can be cast");
    spell
}

// -------------------------------------------------------------- counters

static COUNTERS: &[AbilityDef] = &[
    triggered!(
        Trigger::CounterPut {
            by: PlayerRel::EachPlayer,
            kind: Some(PLUS),
            filter: &YOUR_CREATURE,
        },
        &[],
    ),
    triggered!(
        Trigger::CountersPutTogether {
            by: PlayerRel::You,
            kind: Some(PLUS),
            filter: &Filter::CREATURE,
        },
        &[Effect::GainLife {
            amount: Amount::EventAmount
        }],
    ),
    triggered!(
        Trigger::CounterPut {
            by: PlayerRel::EachOpponent,
            kind: None,
            filter: &Filter::Any,
        },
        &[],
    ),
];
const fn on_each_creature(kind: CounterKind, amount: u32) -> Effect {
    Effect::AddCounterFilter {
        filter: &Filter::CREATURE,
        kind,
        amount: Amount::Fixed(amount),
    }
}
static PUT: &[AbilityDef] = &[
    free(&[on_each_creature(PLUS, 2)], None),
    free(
        &[on_each_creature(PLUS, 1), on_each_creature(PLUS, 1)],
        None,
    ),
    free(&[on_each_creature(CounterKind::Charge, 1)], None),
];

fn counters_board(seed: u64) -> (Bench, ObjectId) {
    let engine = bench_now(
        seed,
        vec![watcher(COUNTERS), tool(PUT), body(BEAR, 2)],
        [
            Seat::with(&[WATCH, TOOL, BEAR, BEAR]),
            Seat::with(&[TOOL, BEAR]),
        ],
    );
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    (engine, watch)
}

#[test]
fn each_counter_triggers_and_one_instruction_triggers_once_with_all_of_them() {
    let (mut engine, watch) = counters_board(99_760);
    to_main(&mut engine, me());
    use_tool(&mut engine, me(), 0);
    settle(&mut engine, me());
    // Two on each of two creatures of mine, and two on the opponent's.
    assert_eq!(fired(&engine, watch), [4, 1, 0]);
    assert_eq!(life(&engine, me()), 20 + 6);

    use_tool(&mut engine, me(), 1);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), [8, 3, 0]);
    assert_eq!(life(&engine, me()), 26 + 3 + 3);

    use_tool(&mut engine, me(), 2);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), [8, 3, 0], "other counters");
}

#[test]
fn who_puts_the_counters_on_is_asked() {
    let (mut engine, watch) = counters_board(99_761);
    to_main(&mut engine, them());
    use_tool(&mut engine, them(), 2);
    settle(&mut engine, them());
    assert_eq!(fired(&engine, watch), [0, 0, 3]);
    use_tool(&mut engine, them(), 0);
    settle(&mut engine, them());
    assert_eq!(fired(&engine, watch), [4, 0, 9]);
}

// ---------------------------------------------------------------- milled

const fn milled(who: PlayerRel, filter: &'static Filter, once: MilledOnce) -> AbilityDef {
    triggered!(
        Trigger::CardsMilled { who, filter, once },
        &[Effect::GainLife {
            amount: Amount::EventAmount
        }],
    )
}
static MILLED: &[AbilityDef] = &[
    milled(PlayerRel::EachPlayer, &Filter::LAND, MilledOnce::Card),
    milled(PlayerRel::EachPlayer, &Filter::LAND, MilledOnce::Player),
    milled(PlayerRel::EachPlayer, &Filter::LAND, MilledOnce::Time),
    milled(PlayerRel::EachPlayer, &Filter::CREATURE, MilledOnce::Time),
    milled(PlayerRel::EachOpponent, &Filter::Any, MilledOnce::Card),
];
const fn mill(amount: u32, target: PlayerRel) -> Effect {
    Effect::Mill {
        amount: Amount::Fixed(amount),
        target,
    }
}
static MILL: &[AbilityDef] = &[
    free(&[mill(3, PlayerRel::EachPlayer)], None),
    free(&[mill(1, PlayerRel::You), mill(2, PlayerRel::You)], None),
];

#[test]
fn milled_cards_trigger_by_card_by_player_or_by_the_time() {
    let mut engine = bench_now(
        99_762,
        vec![watcher(MILLED), tool(MILL)],
        [Seat::with(&[WATCH, TOOL]), Seat::default()],
    );
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    to_main(&mut engine, me());
    use_tool(&mut engine, me(), 0);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), [6, 2, 1, 0, 3]);
    let after_each = life(&engine, me());

    use_tool(&mut engine, me(), 1);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), [9, 4, 3, 0, 3]);
    assert!(life(&engine, me()) > after_each);
}

#[test]
fn that_many_is_how_many_were_milled_at_that_time() {
    static ONCE: &[AbilityDef] = &[milled(
        PlayerRel::EachPlayer,
        &Filter::LAND,
        MilledOnce::Time,
    )];
    let mut engine = bench_now(
        99_763,
        vec![watcher(ONCE), tool(MILL)],
        [Seat::with(&[WATCH, TOOL]), Seat::default()],
    );
    to_main(&mut engine, me());
    use_tool(&mut engine, me(), 0);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20 + 6);
}

// ----------------------------------------------------------- attachments

static ATTACHMENTS: &[AbilityDef] = &[
    triggered!(
        Trigger::AttachmentChanges {
            attachment: &Filter::ARTIFACT,
            to: &YOUR_CREATURE,
            apart: false,
        },
        &[],
    ),
    triggered!(
        Trigger::AttachmentChanges {
            attachment: &Filter::ARTIFACT,
            to: &YOUR_CREATURE,
            apart: true,
        },
        &[],
    ),
];
static GEAR_ABILITIES: &[AbilityDef] = &[
    free(
        &[Effect::AttachSelf {
            target: TargetSpec::Object(&YOUR_CREATURE),
        }],
        Some(TargetReq::one(TargetSpec::Object(&YOUR_CREATURE))),
    ),
    triggered!(
        Trigger::AttachmentChanges {
            attachment: &Filter::This,
            to: &Filter::Any,
            apart: true,
        },
        &[Effect::IfEventObjectMatches {
            filter: &Filter::ControlledBy(PlayerRel::You),
            then: &[Effect::SacrificeEvent],
        }],
    ),
];
static DESTROY: &[AbilityDef] = &[free(
    &[Effect::destroy(TargetSpec::Object(&Filter::Any))],
    Some(TargetReq::one(TargetSpec::Object(&Filter::Any))),
)];

fn gear_board(seed: u64) -> Bench {
    let mut gear = face("Test gear", "{0}", TypeSet::ARTIFACT);
    gear.subtypes = &[artifact::EQUIPMENT];
    let mut engine = bench_now(
        seed,
        vec![
            watcher(ATTACHMENTS),
            tool(DESTROY),
            card(GEAR, gear, KeywordSet::EMPTY, GEAR_ABILITIES),
            body(BEAR, 2),
        ],
        [
            Seat::with(&[WATCH, TOOL, GEAR, BEAR, BEAR, BEAR]),
            Seat::default(),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn put_on(engine: &mut Bench, bear: ObjectId) {
    let gear = the(engine, ZoneLocation::Battlefield, GEAR);
    activate(engine, me(), gear, 0);
    aim(engine, me(), bear);
    settle(engine, me());
}

#[test]
fn an_attachment_that_moves_leaves_one_permanent_and_comes_to_the_other() {
    let mut engine = gear_board(99_764);
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    let gear = the(&engine, ZoneLocation::Battlefield, GEAR);
    let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
    put_on(&mut engine, bears[0]);
    assert_eq!(fired(&engine, watch), [1, 0]);
    assert_eq!(fired(&engine, gear), [0, 0]);

    put_on(&mut engine, bears[1]);
    assert_eq!(fired(&engine, watch), [2, 1]);
    // It is off the first, which is sacrificed; the second keeps it.
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, BEAR),
        bears[1..].to_vec()
    );

    // Attached to what it is attached to, it does not move (CR 701.3b).
    put_on(&mut engine, bears[1]);
    assert_eq!(fired(&engine, watch), [2, 1]);
}

#[test]
fn what_leaves_with_an_attachment_on_it_or_attached_comes_apart() {
    for gear_leaves in [false, true] {
        let mut engine = gear_board(99_765);
        let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
        let gear = the(&engine, ZoneLocation::Battlefield, GEAR);
        let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
        put_on(&mut engine, bears[0]);
        use_tool(&mut engine, me(), 0);
        aim(&mut engine, me(), if gear_leaves { gear } else { bears[0] });
        settle(&mut engine, me());
        assert_eq!(fired(&engine, watch), [1, 1], "gear leaves: {gear_leaves}");
        assert_eq!(fired(&engine, gear), [0, 1], "gear leaves: {gear_leaves}");
        // CR 603.10a: the Equipment's own ability looks back, and the
        // permanent it was on is sacrificed.
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, BEAR),
            bears[1..].to_vec()
        );
    }
}

// ------------------------------------------------------- crew and saddle

static CREWS: &[AbilityDef] = &[
    triggered!(
        Trigger::Crews {
            crew: &YOUR_CREATURE,
            vehicles: true,
            mounts: false,
            in_your_main_phase: false,
        },
        &[Effect::PumpEventObject {
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
            keywords: KeywordSet::EMPTY,
            duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
        }],
    ),
    triggered!(
        Trigger::Crews {
            crew: &YOUR_CREATURE,
            vehicles: false,
            mounts: true,
            in_your_main_phase: false,
        },
        &[],
    ),
    triggered!(
        Trigger::Crews {
            crew: &YOUR_CREATURE,
            vehicles: true,
            mounts: true,
            in_your_main_phase: true,
        },
        &[],
    ),
    triggered!(
        Trigger::Performs {
            action: KeywordAction::BecomeSaddled,
            who: PlayerRel::EachPlayer,
            filter: &YOUR_CREATURE,
        },
        &[],
    ),
];
static CREW: &[AbilityDef] = &[crew!(3)];
static SADDLE: &[AbilityDef] = &[saddle!(2)];

fn ride(engine: &mut Bench, index: u32, riders: &[ObjectId]) -> ObjectId {
    let vehicle = the(engine, ZoneLocation::Battlefield, index);
    activate(engine, me(), vehicle, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseObjects {
                objects: riders.to_vec(),
            },
        )
        .unwrap_or_else(|error| panic!("{error:?} for {:?}", engine.pending()));
    vehicle
}

#[test]
fn every_creature_tapped_for_a_vehicle_crews_it_and_one_for_a_mount_saddles_it() {
    let mut vehicle = creature_face("Vehicle", "{0}", 2, 5);
    vehicle.types = TypeSet::ARTIFACT;
    vehicle.subtypes = &[artifact::VEHICLE];
    let mut mount = creature_face("Mount", "{0}", 2, 5);
    mount.subtypes = &[creature::MOUNT];
    let mut engine = bench_now(
        99_766,
        vec![
            watcher(CREWS),
            card(VEHICLE, vehicle, KeywordSet::EMPTY, CREW),
            card(MOUNT, mount, KeywordSet::EMPTY, SADDLE),
            body(BEAR, 2),
        ],
        [
            Seat::with(&[WATCH, VEHICLE, MOUNT, BEAR, BEAR, BEAR, BEAR]),
            Seat::default(),
        ],
    );
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    let bears = objects(&engine, ZoneLocation::Battlefield, BEAR);
    to_main(&mut engine, me());
    let vehicle = ride(&mut engine, VEHICLE, &bears[..2]);
    // Tapping them is the cost: both abilities are above the crew ability.
    assert_eq!(fired(&engine, watch), [2, 0, 2, 0]);
    settle(&mut engine, me());
    assert_eq!(
        engine
            .state()
            .object(vehicle)
            .expect("the Vehicle")
            .characteristics()
            .power,
        Some(2 + 3 + 3),
        "each of them gives the Vehicle +3/+0"
    );

    ride(&mut engine, MOUNT, &bears[2..3]);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), [2, 1, 3, 1]);
    // Saddled already: it does not become saddled again.
    ride(&mut engine, MOUNT, &bears[3..]);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), [2, 2, 4, 1]);

    to_main(&mut engine, them());
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    to_main(&mut engine, me());
    walk_until(&mut engine, |e| {
        holds_priority_in(e, me(), crate::turn::Step::Upkeep)
            || holds_priority_in(e, me(), crate::turn::Step::EndStep)
    });
    ride(&mut engine, VEHICLE, &bears[..2]);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), [4, 2, 4, 1], "not in a main phase");
}

// ------------------------------------------- spells countered and copied

const fn performs(action: KeywordAction, who: PlayerRel, filter: &'static Filter) -> AbilityDef {
    triggered!(
        Trigger::Performs {
            action,
            who,
            filter
        },
        &[]
    )
}
static SPELLS: &[AbilityDef] = &[
    performs(KeywordAction::CounterSpell, PlayerRel::You, &Filter::Any),
    performs(
        KeywordAction::HaveSpellCountered,
        PlayerRel::You,
        &Filter::Any,
    ),
    performs(
        KeywordAction::CopySpell,
        PlayerRel::You,
        &Filter::HasType(TypeSet::INSTANT),
    ),
];
static BLANK: &[AbilityDef] = &[spell!(&[Effect::gain_life(1)])];
static COUNTER_IT: &[AbilityDef] = &[spell!(
    &[Effect::CounterTargetSpell],
    targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
)];
static COPY_IT: &[AbilityDef] = &[spell!(
    &[Effect::CopyTargetSpell { mods: &[] }],
    targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
)];

fn instant(index: u32, name: &'static str, abilities: &'static [AbilityDef]) -> &'static CardDef {
    card(
        index,
        face(name, "{0}", TypeSet::INSTANT),
        KeywordSet::EMPTY,
        abilities,
    )
}

#[test]
fn who_counters_a_spell_and_whose_is_countered_are_two_triggers() {
    let mut engine = bench_now(
        99_767,
        vec![
            watcher(SPELLS),
            instant(SPELL, "Blank", BLANK),
            instant(COUNTER, "Counter it", COUNTER_IT),
            instant(COPIER, "Copy it", COPY_IT),
        ],
        [
            Seat::with(&[WATCH]).holding(&[SPELL, SPELL, COPIER, COUNTER]),
            Seat::with(&[WATCH]).holding(&[COUNTER]),
        ],
    );
    let watches = objects(&engine, ZoneLocation::Battlefield, WATCH);
    to_main(&mut engine, me());
    let mine = cast(&mut engine, me(), SPELL);
    cast(&mut engine, them(), COUNTER);
    aim(&mut engine, them(), mine);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 20, "it was countered");
    assert_eq!(fired(&engine, watches[0]), [0, 1, 0]);
    assert_eq!(fired(&engine, watches[1]), [1, 0, 0]);

    // The copy of the second is countered: it was never cast.
    let mine = cast(&mut engine, me(), SPELL);
    cast(&mut engine, me(), COPIER);
    aim(&mut engine, me(), mine);
    walk_until(&mut engine, |e| fired::<3>(e, watches[0])[2] == 1);
    let copy = *engine
        .state()
        .zones
        .list(ZoneLocation::Stack)
        .iter()
        .find(|id| {
            engine
                .state()
                .object(**id)
                .is_some_and(|o| o.kind == crate::object::ObjectKind::Spell && !o.is_card())
        })
        .expect("the copy");
    cast(&mut engine, me(), COUNTER);
    aim(&mut engine, me(), copy);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 21, "only the original resolved");
    assert_eq!(fired(&engine, watches[0]), [1, 1, 1]);
    assert_eq!(fired(&engine, watches[1]), [1, 0, 0]);
}

// -------------------------------------------------------- what is done

static ACTIONS: &[AbilityDef] = &[
    performs(KeywordAction::Proliferate, PlayerRel::You, &Filter::Any),
    performs(
        KeywordAction::Shuffle,
        PlayerRel::EachOpponent,
        &Filter::Any,
    ),
    performs(
        KeywordAction::BecomeMonarch,
        PlayerRel::EachPlayer,
        &Filter::Any,
    ),
    performs(
        KeywordAction::ChooseRingBearer,
        PlayerRel::You,
        &YOUR_CREATURE,
    ),
    performs(
        KeywordAction::Explore,
        PlayerRel::EachPlayer,
        &YOUR_CREATURE,
    ),
    performs(
        KeywordAction::ExploreLand,
        PlayerRel::EachPlayer,
        &YOUR_CREATURE,
    ),
    performs(
        KeywordAction::ExploreNonland,
        PlayerRel::EachPlayer,
        &YOUR_CREATURE,
    ),
    performs(
        KeywordAction::Transform,
        PlayerRel::EachPlayer,
        // What it turned into is what is asked about.
        &Filter::And(&[YOUR_CREATURE, Filter::PowerAtLeast(5)]),
    ),
    performs(KeywordAction::Evolve, PlayerRel::EachPlayer, &YOUR_CREATURE),
    performs(
        KeywordAction::BecomeRenowned,
        PlayerRel::EachPlayer,
        &YOUR_CREATURE,
    ),
    performs(
        KeywordAction::LoseGame,
        PlayerRel::EachOpponent,
        &Filter::Any,
    ),
];
static DO: &[AbilityDef] = &[
    free(&[Effect::Proliferate], None),
    free(
        &[Effect::ShuffleLibrary {
            who: PlayerRel::EachOpponent,
        }],
        None,
    ),
    free(
        &[Effect::ShuffleLibrary {
            who: PlayerRel::You,
        }],
        None,
    ),
    free(&[Effect::BecomeMonarch(PlayerRel::You)], None),
    free(&[Effect::RingTemptsYou], None),
    free(
        &[Effect::Explore {
            target: TargetSpec::Object(&YOUR_CREATURE),
        }],
        Some(TargetReq::one(TargetSpec::Object(&YOUR_CREATURE))),
    ),
    free(&[Effect::LoseGame], None),
    free(&[Effect::PutFromHandOnTop { count: 1 }], None),
];
static TURN: &[AbilityDef] = &[free(&[Effect::TransformSource], None)];
static RENOWN: &[AbilityDef] = &[free(&[Effect::BecomeRenowned(1)], None)];

fn turner() -> &'static CardDef {
    let front = FaceDef {
        abilities: TURN,
        ..creature_face("Small side", "{0}", 1, 1)
    };
    let back = FaceDef {
        abilities: TURN,
        castable_from_hand: false,
        ..creature_face("Large side", "{0}", 5, 5)
    };
    Box::leak(Box::new(CardDef {
        faces: Box::leak(Box::new([front, back])),
        abilities: &[],
        ..*body(TURNER, 1)
    }))
}

fn actions_board(seed: u64) -> (Bench, ObjectId) {
    let mut engine = bench_now(
        seed,
        vec![
            watcher(ACTIONS),
            tool(DO),
            turner(),
            body(OGRE, 4),
            card(
                GROWER,
                creature_face("Grower", "{0}", 1, 1),
                KeywordSet::EVOLVE,
                RENOWN,
            ),
        ],
        [
            Seat::with(&[WATCH, TOOL, TURNER, GROWER]).holding(&[OGRE]),
            Seat::with(&[TOOL]),
            Seat::with(&[TOOL]),
        ],
    );
    to_main(&mut engine, me());
    let watch = the(&engine, ZoneLocation::Battlefield, WATCH);
    (engine, watch)
}

fn only(positions: &[usize]) -> [usize; 11] {
    let mut times = [0; 11];
    for &position in positions {
        times[position] += 1;
    }
    times
}

#[test]
fn what_a_player_does_triggers_for_the_player_asked_about() {
    for (index, heard) in [
        (0, &[0][..]),
        // Two opponents shuffle; what I shuffle is not theirs.
        (1, &[1, 1]),
        (2, &[]),
        (3, &[2]),
        (4, &[3]),
        (5, &[4, 5]),
    ] {
        let (mut engine, watch) = actions_board(99_768);
        use_tool(&mut engine, me(), index);
        if index == 5 {
            let grower = the(&engine, ZoneLocation::Battlefield, GROWER);
            aim(&mut engine, me(), grower);
        }
        settle(&mut engine, me());
        assert_eq!(fired(&engine, watch), only(heard), "action {index}");
    }
}

#[test]
fn a_nonland_card_that_is_explored_is_not_a_land_card() {
    let (mut engine, watch) = actions_board(99_772);
    let ogre = the(&engine, ZoneLocation::Hand(me()), OGRE);
    use_tool(&mut engine, me(), 7);
    walk_until(&mut engine, |e| {
        e.state().zones.stack_is_empty()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
            || matches!(e.pending(), Pending::ChooseCards { .. })
    });
    if matches!(engine.pending(), Pending::ChooseCards { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseObjects {
                    objects: vec![ogre],
                },
            )
            .expect("the one card in hand");
        settle(&mut engine, me());
    }
    use_tool(&mut engine, me(), 5);
    let grower = the(&engine, ZoneLocation::Battlefield, GROWER);
    aim(&mut engine, me(), grower);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), only(&[4, 6]));
}

#[test]
fn what_becomes_of_a_permanent_triggers_once() {
    let (mut engine, watch) = actions_board(99_769);
    let turner = the(&engine, ZoneLocation::Battlefield, TURNER);
    activate(&mut engine, me(), turner, 0);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), only(&[7]));
    // Back to its small side, which nobody asked about.
    activate(&mut engine, me(), turner, 0);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), only(&[7]));

    let grower = the(&engine, ZoneLocation::Battlefield, GROWER);
    activate(&mut engine, me(), grower, 0);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), only(&[7, 9]));
    // CR 702.112a: it is renowned already.
    activate(&mut engine, me(), grower, 0);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), only(&[7, 9]));

    cast(&mut engine, me(), OGRE);
    settle(&mut engine, me());
    assert_eq!(fired(&engine, watch), only(&[7, 8, 9]));
}

#[test]
fn an_opponent_who_loses_is_heard_by_who_plays_on() {
    let (mut engine, watch) = actions_board(99_770);
    use_tool(&mut engine, them(), 6);
    walk_until(&mut engine, |e| {
        e.state().zones.stack_is_empty()
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == me())
    });
    assert_eq!(fired(&engine, watch), only(&[10]));
}

#[test]
fn a_game_nobody_watches_in_journals_none_of_it() {
    let mut engine = bench_now(
        99_771,
        vec![
            watcher(&[]),
            tool(DO),
            turner(),
            body(OGRE, 4),
            body(GROWER, 1),
        ],
        [
            Seat::with(&[WATCH, TOOL, TURNER, GROWER]),
            Seat::with(&[TOOL]),
        ],
    );
    to_main(&mut engine, me());
    for index in [0, 1, 3, 5] {
        use_tool(&mut engine, me(), index);
        if index == 5 {
            let grower = the(&engine, ZoneLocation::Battlefield, GROWER);
            aim(&mut engine, me(), grower);
        }
        settle(&mut engine, me());
    }
    assert!(!engine.journal().entries().iter().any(|entry| matches!(
        entry.event,
        crate::event::GameEvent::Performed { .. }
            | crate::event::GameEvent::Milled { .. }
            | crate::event::GameEvent::AttachmentChanged { .. }
            | crate::event::GameEvent::Crewed { .. }
    )));
}
