//! "Whenever …, you may …. Do this only once each turn."
//! (`Effect::MayDoOnceEachTurn`): declining spends nothing, doing it spends
//! the turn's go, and the go belongs to the permanent as it is now.

use super::*;
use baylee_cards_dsl::{
    Amount, CopyMod, CounterKind, Filter, PlayerRel, TargetSpec, Trigger, spell, triggered,
};

/// "Whenever you gain life, you may put that many +1/+1 counters on each
/// creature you control. Do this only once each turn."
const PARAGON: u32 = 9710;
/// "Whenever you cast an instant spell, you may copy that spell. Do this
/// only once each turn."
const MIRROR: u32 = 9711;
/// The mirror whose copy is altered: "…, except the copy isn't legendary."
const BENT_MIRROR: u32 = 9717;
/// A vanilla 1/1.
const CUB: u32 = 9712;
/// "{0} instant: You gain 3 life."
const TONIC: u32 = 9713;
/// "{0} instant: Counter target spell."
const DENY: u32 = 9714;
/// "{0}: Exile target enchantment, then return it."
const BLINKER: u32 = 9715;
/// "Whenever you gain life, you may put a +1/+1 counter on target creature.
/// Do this only once each turn."
const MENTOR: u32 = 9716;

static PARAGON_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::GainsLife(PlayerRel::You),
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::AddCounterFilter {
            filter: &Filter::YOUR_CREATURE,
            kind: CounterKind::P1P1,
            amount: Amount::EventAmount,
        }],
    }]
)];
static MIRROR_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::And(&[Filter::INSTANT, Filter::ControlledByYou])),
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::CopyEventSpellOrAbility],
    }]
)];
static BENT_MIRROR_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::And(&[Filter::INSTANT, Filter::ControlledByYou])),
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::CopySpellOrAbility {
            target: TargetSpec::EventObject,
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[CopyMod::RemoveSupertype(
                baylee_core::types::SupertypeSet::LEGENDARY
            )],
            may_choose_new_targets: false,
        }],
    }]
)];
static MENTOR_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::GainsLife(PlayerRel::You),
    &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1),
        }],
    }],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
)];
static TONIC_ABILITIES: &[AbilityDef] = &[spell!(&[Effect::gain_life(3)])];
static DENY_ABILITIES: &[AbilityDef] = &[spell!(
    &[Effect::CounterTargetSpell],
    targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
)];
static BLINKER_ABILITIES: &[AbilityDef] = &[free(
    &[Effect::blink_to_owner(TargetSpec::Object(
        &Filter::ENCHANTMENT,
    ))],
    Some(TargetReq::one(TargetSpec::Object(&Filter::ENCHANTMENT))),
)];

fn board(mine: &[u32], hand: &[u32], theirs: &[u32]) -> Bench {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let enchantment = |name| face(name, "{2}", TypeSet::ENCHANTMENT);
    let instant = |name| face(name, "{0}", TypeSet::INSTANT);
    let mut engine = bench_now(
        3510,
        vec![
            of(PARAGON, enchantment("Paragon"), PARAGON_ABILITIES),
            of(MIRROR, enchantment("Mirror"), MIRROR_ABILITIES),
            of(
                BENT_MIRROR,
                enchantment("Bent Mirror"),
                BENT_MIRROR_ABILITIES,
            ),
            of(MENTOR, enchantment("Mentor"), MENTOR_ABILITIES),
            of(CUB, creature_face("Cub", "{1}", 1, 1), &[]),
            of(TONIC, instant("Tonic"), TONIC_ABILITIES),
            of(DENY, instant("Deny"), DENY_ABILITIES),
            of(
                BLINKER,
                face("Blinker", "{2}", TypeSet::ARTIFACT),
                BLINKER_ABILITIES,
            ),
        ],
        [
            Seat::with(mine).holding(hand),
            Seat::default().holding(theirs),
        ],
    );
    to_main(&mut engine, me());
    engine
}

/// Casts one Tonic from my hand.
fn cast_tonic(engine: &mut Bench) -> ObjectId {
    let tonic = objects(engine, ZoneLocation::Hand(me()), TONIC)[0];
    engine
        .apply(me(), PlayerAction::CastSpell { card: tonic })
        .unwrap();
    tonic
}

/// Lets the stack resolve, answering every "you may" with `answer`, and
/// returns how often it was asked.
fn resolve(engine: &mut Bench, answer: bool) -> usize {
    let mut asked = 0;
    loop {
        walk_until(engine, |e| {
            matches!(e.pending(), Pending::YesNo { .. })
                || (e.state().zones.stack_is_empty()
                    && matches!(e.pending(), Pending::Priority { player, .. } if *player == me()))
        });
        let Pending::YesNo { player, .. } = engine.pending().clone() else {
            return asked;
        };
        assert_eq!(player, me(), "its controller is asked");
        asked += 1;
        engine.apply(player, PlayerAction::YesNo(answer)).unwrap();
    }
}

fn counters(engine: &Bench) -> u16 {
    let cub = the(engine, ZoneLocation::Battlefield, CUB);
    engine
        .state()
        .object(cub)
        .unwrap()
        .counters
        .get(CounterKind::P1P1)
}

#[test]
fn declining_keeps_the_go_and_doing_it_spends_it_until_the_next_turn() {
    let mut engine = board(&[PARAGON, CUB], &[TONIC; 4], &[]);
    let gain = |engine: &mut Bench, answer| {
        cast_tonic(engine);
        (resolve(engine, answer), counters(engine))
    };
    assert_eq!(gain(&mut engine, false), (1, 0), "asked, declined");
    assert_eq!(gain(&mut engine, true), (1, 3), "asked again, and done");
    assert_eq!(gain(&mut engine, true), (0, 3), "done this turn already");
    to_main(&mut engine, them());
    to_main(&mut engine, me());
    assert_eq!(gain(&mut engine, true), (1, 6), "a new turn, a new go");
}

#[test]
fn a_permanent_that_left_and_returned_has_a_go_of_its_own() {
    let mut engine = board(&[PARAGON, CUB, BLINKER], &[TONIC; 2], &[]);
    cast_tonic(&mut engine);
    assert_eq!(resolve(&mut engine, true), 1);
    let blinker = the(&engine, ZoneLocation::Battlefield, BLINKER);
    let paragon = the(&engine, ZoneLocation::Battlefield, PARAGON);
    activate(&mut engine, me(), blinker, 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![paragon],
                players: vec![],
            },
        )
        .unwrap();
    settle(&mut engine, me());
    cast_tonic(&mut engine);
    assert_eq!((resolve(&mut engine, true), counters(&engine)), (1, 6));
}

/// The spell is copied as it last existed on the stack, so countering it
/// in response saves nothing (CR 707.10, 608.2h).
#[test]
fn a_spell_countered_in_response_is_still_copied() {
    for (mirror, countered) in [
        (MIRROR, false),
        (MIRROR, true),
        (BENT_MIRROR, false),
        (BENT_MIRROR, true),
    ] {
        let mut engine = board(&[mirror], &[TONIC], &[DENY]);
        let tonic = cast_tonic(&mut engine);
        if countered {
            walk_until(
                &mut engine,
                |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == them()),
            );
            let deny = the(&engine, ZoneLocation::Hand(them()), DENY);
            engine
                .apply(them(), PlayerAction::CastSpell { card: deny })
                .unwrap();
            engine
                .apply(
                    them(),
                    PlayerAction::ChooseTargets {
                        objects: vec![tonic],
                        players: vec![],
                    },
                )
                .unwrap();
        }
        assert_eq!(resolve(&mut engine, true), 1);
        let copied_only = if countered { 3 } else { 6 };
        assert_eq!(
            life(&engine, me()),
            20 + copied_only,
            "{mirror} {countered}"
        );
    }
}

/// Once the turn's go is spent, a trigger with a target asks for no decision
/// and does nothing. (It should not even trigger, CR 603.2h; whether it takes
/// a target first is left open here.)
#[test]
fn a_targeted_trigger_after_the_go_is_spent_does_nothing() {
    let mut engine = board(&[MENTOR, CUB], &[TONIC; 2], &[]);
    let cub = the(&engine, ZoneLocation::Battlefield, CUB);
    for asked in [1, 0] {
        cast_tonic(&mut engine);
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. }) || e.state().zones.stack_is_empty()
        });
        if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
            engine
                .apply(
                    me(),
                    PlayerAction::ChooseTargets {
                        objects: vec![cub],
                        players: vec![],
                    },
                )
                .unwrap();
        }
        assert_eq!((resolve(&mut engine, true), counters(&engine)), (asked, 1));
    }
}
