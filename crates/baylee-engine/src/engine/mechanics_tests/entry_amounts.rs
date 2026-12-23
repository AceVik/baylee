//! "Each other creature you control enters with a number of additional
//! counters equal to …" (`Modifier::AdditionalCounterOnEntryByAmount`), asked
//! of its source or of the permanent that enters, and mana from an artifact,
//! a Cave or a Desert (`SpentManaSource`, `Amount::ManaSpentFrom`).

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, Modifier, PlayerRel, SpentManaSource, Trigger, ZoneRef,
    static_ability, triggered,
};
use baylee_core::generated::subtypes;
use baylee_core::mana::ManaColor;

const WEAVER: u32 = 99_780;
const COIN: u32 = 99_781;
const CYCLE: u32 = 99_782;
const FUTURE: u32 = 99_783;
const COLONY: u32 = 99_784;
const CHAOS: u32 = 99_785;
const ROCK: u32 = 99_786;
const CAVE: u32 = 99_787;
const SMALL: u32 = 99_788;
const LARGE: u32 = 99_789;
const BOLT: u32 = 99_790;

static OTHER: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::Not(&Filter::This),
]);
/// "Each other creature you control enters with a number of additional +1/+1
/// counters on it equal to [this creature]'s toughness."
static WEAVES: &[AbilityDef] = &[static_ability!(
    OTHER,
    Modifier::AdditionalCounterOnEntryByAmount {
        kind: CounterKind::P1P1,
        amount: &Amount::SourceToughness,
        of_it: false,
    }
)];
/// "… with an additional +1/+1 counter on it for each mana from an artifact
/// source spent to cast it."
static COINS: &[AbilityDef] = &[static_ability!(
    Filter::YOUR_CREATURE,
    Modifier::AdditionalCounterOnEntryByAmount {
        kind: CounterKind::P1P1,
        amount: &Amount::ManaSpentFrom(SpentManaSource::Artifact),
        of_it: true,
    }
)];
/// "… with an additional +1/+1 counter on it if its mana value is 4 or less.
/// Otherwise, it enters with three."
static CYCLES: &[AbilityDef] = &[
    static_ability!(
        Filter::And(&[Filter::YOUR_CREATURE, Filter::CmcAtMost(4)]),
        Modifier::AdditionalCounterOnEntryByAmount {
            kind: CounterKind::P1P1,
            amount: &Amount::Fixed(1),
            of_it: false,
        }
    ),
    static_ability!(
        Filter::And(&[Filter::YOUR_CREATURE, Filter::CmcAtLeast(5)]),
        Modifier::AdditionalCounterOnEntryByAmount {
            kind: CounterKind::P1P1,
            amount: &Amount::Fixed(3),
            of_it: false,
        }
    ),
];
/// "… for each land that entered the battlefield under your control this
/// turn."
static ENDS: &[AbilityDef] = &[static_ability!(
    Filter::YOUR_CREATURE,
    Modifier::AdditionalCounterOnEntryByAmount {
        kind: CounterKind::P1P1,
        amount: &Amount::EnteredThisTurn {
            filter: &Filter::LAND,
            from: None,
            to: ZoneRef::Battlefield,
            owner_or_ctrl: PlayerRel::You,
            exclude_source: false,
        },
        of_it: false,
    }
)];
/// "When [this] enters, you gain 1 life for each mana from a Cave spent to
/// cast it."
static COUNTS_CAVES: &[AbilityDef] = &[triggered!(
    Trigger::EntersBattlefield(&Filter::This),
    &[Effect::GainLife {
        amount: Amount::ManaSpentFrom(SpentManaSource::Cave),
    }]
)];
/// "Each spell you cast has split second if mana from an artifact was spent
/// to cast it."
static CONTROLS: &[AbilityDef] = &[static_ability!(
    Filter::And(&[
        Filter::InZone(ZoneRef::Stack),
        Filter::WasCastByYou,
        Filter::ManaFromSpentAtLeast(SpentManaSource::Artifact, 1),
    ]),
    Modifier::AddKeyword(KeywordSet::SPLIT_SECOND)
)];
static TAPS: &[AbilityDef] = &[baylee_cards_dsl::mana_ability!(
    baylee_cards_dsl::cost!(TapSelf),
    &[Effect::mana(ManaColor::Colorless, 1)]
)];

fn defs() -> Vec<&'static CardDef> {
    let plain = KeywordSet::EMPTY;
    let mut cave = land_face("Cave");
    cave.subtypes = Box::leak(Box::new([subtypes::land::CAVE]));
    let enchantment = |name| face(name, "{0}", TypeSet::ENCHANTMENT);
    vec![
        card(WEAVER, creature_face("Weaver", "{0}", 1, 2), plain, WEAVES),
        card(COIN, enchantment("Coin"), plain, COINS),
        card(CYCLE, enchantment("Cycle"), plain, CYCLES),
        card(FUTURE, enchantment("Future"), plain, ENDS),
        card(
            COLONY,
            face("Colony", "{2}", TypeSet::ENCHANTMENT),
            plain,
            COUNTS_CAVES,
        ),
        card(CHAOS, enchantment("Chaos"), plain, CONTROLS),
        card(ROCK, face("Rock", "{0}", TypeSet::ARTIFACT), plain, TAPS),
        card(CAVE, cave, plain, TAPS),
        card(SMALL, creature_face("Small", "{3}", 1, 1), plain, &[]),
        card(LARGE, creature_face("Large", "{5}", 1, 1), plain, &[]),
        card(BOLT, face("Bolt", "{0}", TypeSet::INSTANT), plain, &[]),
    ]
}

fn board(revision: u16, mine: &[u32], hand: &[u32]) -> Bench {
    let mut engine = bench_at(
        revision,
        780,
        defs(),
        [
            Seat::with(mine).holding(hand),
            Seat::default().holding(&[BOLT]),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn now(mine: &[u32], hand: &[u32]) -> Bench {
    board(baylee_core::preset::RULES_REVISION, mine, hand)
}

/// Taps every permanent of this kind for its mana.
fn tap(engine: &mut Bench, index: u32) {
    for source in objects(engine, ZoneLocation::Battlefield, index) {
        activate(engine, me(), source, 0);
    }
}

fn floating(engine: &mut Bench, n: u32) {
    engine.state.players[0]
        .mana_pool
        .add(ManaColor::Colorless, n);
    engine.refresh_offer();
}

fn announce(engine: &mut Bench, index: u32) {
    let card = the(engine, ZoneLocation::Hand(me()), index);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("the spell is cast");
}

/// The +1/+1 counters on the creature once it is on the battlefield.
fn enters_with(engine: &mut Bench, index: u32) -> u16 {
    announce(engine, index);
    settle(engine, me());
    let creature = the(engine, ZoneLocation::Battlefield, index);
    engine
        .state()
        .object(creature)
        .expect("it is there")
        .counters
        .get(CounterKind::P1P1)
}

/// The toughness is the one the source has as the creature enters, and the
/// source gives itself nothing.
#[test]
fn others_enter_with_the_sources_toughness() {
    let mut engine = now(&[WEAVER], &[SMALL]);
    let weaver = the(&engine, ZoneLocation::Battlefield, WEAVER);
    let counters = |engine: &Bench| {
        engine
            .state()
            .object(weaver)
            .expect("it is there")
            .counters
            .get(CounterKind::P1P1)
    };
    assert_eq!(counters(&engine), 0);
    engine
        .state
        .object_mut(weaver)
        .expect("it is there")
        .counters
        .add(CounterKind::P1P1, 2);
    engine.state.refresh_characteristics();
    floating(&mut engine, 3);
    assert_eq!(enters_with(&mut engine, SMALL), 4);
    assert_eq!(counters(&engine), 2);
}

/// Two mana from artifacts and one from elsewhere: two counters. A creature
/// that was put onto the battlefield was cast with none.
#[test]
fn each_mana_from_an_artifact_is_a_counter() {
    let mut engine = now(&[COIN, ROCK, ROCK, CAVE], &[SMALL]);
    tap(&mut engine, ROCK);
    tap(&mut engine, CAVE);
    assert_eq!(enters_with(&mut engine, SMALL), 2);

    let mut engine = now(&[COIN, CAVE, CAVE, CAVE], &[SMALL]);
    tap(&mut engine, CAVE);
    assert_eq!(enters_with(&mut engine, SMALL), 0, "no artifact made it");
}

/// One counter up to a mana value of 4, three from 5 on.
#[test]
fn the_mana_value_of_what_enters_says_how_many() {
    let mut engine = now(&[CYCLE], &[SMALL, LARGE]);
    floating(&mut engine, 8);
    assert_eq!(enters_with(&mut engine, SMALL), 1);
    assert_eq!(enters_with(&mut engine, LARGE), 3);
}

/// Each land of the turn, and none before the first.
#[test]
fn each_land_that_entered_this_turn_is_a_counter() {
    let mut engine = now(&[FUTURE], &[SMALL, SMALL, CAVE]);
    floating(&mut engine, 6);
    let first = objects(&engine, ZoneLocation::Hand(me()), SMALL)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: first })
        .expect("the spell is cast");
    settle(&mut engine, me());
    let counters = |engine: &Bench| -> Vec<u16> {
        let mut all: Vec<u16> = objects(engine, ZoneLocation::Battlefield, SMALL)
            .into_iter()
            .filter_map(|id| engine.state().object(id))
            .map(|o| o.counters.get(CounterKind::P1P1))
            .collect();
        all.sort_unstable();
        all
    };
    assert_eq!(counters(&engine), [0]);
    let land = the(&engine, ZoneLocation::Hand(me()), CAVE);
    engine
        .apply(me(), PlayerAction::PlayLand { card: land })
        .expect("a land is played");
    let second = the(&engine, ZoneLocation::Hand(me()), SMALL);
    engine
        .apply(me(), PlayerAction::CastSpell { card: second })
        .expect("the spell is cast");
    settle(&mut engine, me());
    assert_eq!(counters(&engine), [0, 1]);
}

/// The permanent's trigger reads what its spell was paid with.
#[test]
fn a_permanent_counts_the_mana_from_caves_its_spell_took() {
    for (caves, rocks, gained) in [(2, 0, 2), (1, 1, 1), (0, 2, 0)] {
        let mut mine = vec![CAVE; caves];
        mine.extend(vec![ROCK; rocks]);
        let mut engine = now(&mine, &[COLONY]);
        tap(&mut engine, CAVE);
        tap(&mut engine, ROCK);
        let before = life(&engine, me());
        announce(&mut engine, COLONY);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + gained, "{caves} Caves");
    }
}

/// While a spell paid with an artifact's mana is on the stack the opponent
/// casts nothing; one paid with a land's leaves them free to.
#[test]
fn a_spell_paid_from_an_artifact_has_split_second() {
    for (source, answered) in [(ROCK, false), (CAVE, true)] {
        let mut engine = now(&[CHAOS, source, source, source], &[SMALL]);
        tap(&mut engine, source);
        announce(&mut engine, SMALL);
        let bolt = the(&engine, ZoneLocation::Hand(them()), BOLT);
        engine
            .apply(me(), PlayerAction::PassPriority)
            .expect("priority is passed");
        let Pending::Priority { player, legal } = engine.pending().clone() else {
            panic!("{:?}", engine.pending());
        };
        assert_eq!(player, them());
        assert_eq!(legal.castable.contains(&bolt), answered, "{source}");
    }
}

/// COMPAT(rules_revision 6): below it the new facts of a mana's source are
/// not hashed, and nothing else tells the two apart.
#[test]
fn what_else_the_source_was_is_hashed_from_revision_6() {
    for (revision, hashed) in [(5, false), (6, true)] {
        let mut engine = board(revision, &[ROCK, CAVE], &[]);
        tap(&mut engine, ROCK);
        tap(&mut engine, CAVE);
        let kept: Vec<(u32, crate::mana_provenance::ManaProvenance)> = engine
            .state()
            .restriction_info
            .iter()
            .filter(|(_, p)| p.from_later_kinds != 0)
            .map(|(id, p)| (*id, *p))
            .collect();
        assert_eq!(kept.len(), 2);
        let state = engine.dev_state_mut(me()).expect("the harness may set up");
        let with = state.snapshot_hash();
        for (id, mut provenance) in kept {
            provenance.from_later_kinds = 0;
            state.keep_provenance(id, provenance);
        }
        assert_eq!(with != state.snapshot_hash(), hashed, "revision {revision}");
    }
}
