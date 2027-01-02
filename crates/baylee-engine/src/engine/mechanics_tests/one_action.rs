//! Triggers on one action a player or a permanent takes: proliferating,
//! milling, becoming the monarch, tapping, countering a spell, getting
//! counters, activating an exhaust ability, choosing a Ring-bearer. And what
//! counters a permanent had as it died.

use super::*;
use baylee_cards_dsl::{
    ActivatedAbilityKind, ActivatedUse, Amount, CounterKind, Filter, KeywordAction, PlayerRel,
    TargetSpec, Trigger, activated, cost, triggered,
};

const EARS: u32 = 99_820;
const DOER: u32 = 99_821;
const CHANT: u32 = 99_822;

const fn gains(amount: Amount) -> Effect {
    Effect::GainLife { amount }
}

const fn hears(action: KeywordAction, who: PlayerRel, filter: &'static Filter) -> Trigger {
    Trigger::Performs {
        action,
        who,
        filter,
    }
}

static HEARS: &[AbilityDef] = &[
    triggered!(
        hears(KeywordAction::Proliferate, PlayerRel::You, &Filter::Any),
        &[gains(Amount::Fixed(1))]
    ),
    triggered!(
        hears(KeywordAction::Mill, PlayerRel::EachOpponent, &Filter::LAND),
        &[gains(Amount::Fixed(1))]
    ),
    triggered!(
        hears(KeywordAction::BecomeMonarch, PlayerRel::You, &Filter::Any),
        &[gains(Amount::Fixed(1))]
    ),
    triggered!(
        hears(
            KeywordAction::Tap,
            PlayerRel::You,
            &Filter::OPPONENT_CREATURE
        ),
        &[gains(Amount::Fixed(1))]
    ),
    triggered!(
        hears(KeywordAction::CounterSpell, PlayerRel::You, &Filter::Any),
        &[gains(Amount::Fixed(1))]
    ),
    triggered!(
        Trigger::GetsPlayerCounters {
            who: PlayerRel::You,
            kind: CounterKind::Energy,
        },
        &[gains(Amount::EventAmount)]
    ),
    triggered!(
        Trigger::SpellOrAbility {
            who: PlayerRel::You,
            spell: None,
            ability: Some(ActivatedUse {
                source: &Filter::Any,
                loyalty: None,
                mana: None,
                with_x: false,
                kind: Some(ActivatedAbilityKind::Exhaust),
            }),
        },
        &[gains(Amount::Fixed(1))]
    ),
    triggered!(
        hears(
            KeywordAction::BecomeRenowned,
            PlayerRel::EachPlayer,
            &Filter::YOUR_CREATURE
        ),
        &[gains(Amount::Fixed(1))]
    ),
    triggered!(
        Trigger::RingBearerChosen(&Filter::YOUR_CREATURE),
        &[gains(Amount::Fixed(1))]
    ),
    triggered!(
        Trigger::Dies(&Filter::CREATURE),
        &[gains(Amount::EventCountersTotal)]
    ),
];

const PROLIFERATE: u32 = 0;
const MILL: u32 = 1;
const CROWN: u32 = 2;
const TAP: u32 = 3;
const COUNTER: u32 = 4;
const ENERGY: u32 = 5;
const EXHAUST: u32 = 6;
const RENOWN: u32 = 7;
const RING: u32 = 8;
const MARK: u32 = 9;
const ONLY_ONCE: u32 = 10;
const DESTROY: u32 = 11;

static DOES: &[AbilityDef] = &[
    activated!(cost!("{0}"), &[Effect::Proliferate]),
    activated!(
        cost!("{0}"),
        &[Effect::Mill {
            amount: Amount::Fixed(2),
            target: PlayerRel::EachPlayer,
        }]
    ),
    activated!(cost!("{0}"), &[Effect::BecomeMonarch(PlayerRel::You)]),
    activated!(
        cost!("{0}"),
        &[Effect::TapTarget],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),
    activated!(
        cost!("{0}"),
        &[Effect::CounterTargetSpell],
        target = Some(TargetSpec::Spell(&Filter::Any))
    ),
    activated!(
        cost!("{0}"),
        &[Effect::PlayerCounters {
            who: PlayerRel::EachPlayer,
            kind: CounterKind::Energy,
            amount: Amount::Fixed(3),
        }]
    ),
    activated!(
        cost!("{0}"),
        &[Effect::BecomeMonarch(PlayerRel::EachOpponent)],
        limit = ActivationLimit::Exhaust
    ),
    activated!(cost!("{0}"), &[Effect::BecomeRenowned(1)]),
    activated!(cost!("{0}"), &[Effect::RingTemptsYou]),
    activated!(
        cost!("{0}"),
        &[
            Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::Fixed(3),
            },
            Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1),
            },
        ],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),
    activated!(
        cost!("{0}"),
        &[Effect::BecomeMonarch(PlayerRel::EachOpponent)],
        limit = ActivationLimit::OncePerPermanent
    ),
    activated!(
        cost!("{0}"),
        &[Effect::Destroy {
            target: TargetSpec::Object(&Filter::CREATURE),
            no_regen: false,
        }],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),
];

static CHANTS: &[AbilityDef] = &[baylee_cards_dsl::spell!(&[gains(Amount::Fixed(100))])];

/// My listener and a creature on each side that does it all.
fn table() -> Bench {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut engine = bench_now(
        912,
        vec![
            of(EARS, face("Ears", "{2}", TypeSet::ENCHANTMENT), HEARS),
            of(DOER, creature_face("Doer", "{2}", 2, 2), DOES),
            of(CHANT, face("Chant", "{0}", TypeSet::INSTANT), CHANTS),
        ],
        [
            Seat::with(&[EARS, DOER]).holding(&[CHANT]).at(20),
            Seat::with(&[DOER]).at(20),
        ],
    );
    to_main(&mut engine, me());
    engine
}

fn doer(engine: &Bench, seat: PlayerId) -> ObjectId {
    objects(engine, ZoneLocation::Battlefield, DOER)
        .into_iter()
        .find(|&id| engine.state().object(id).unwrap().controller == seat)
        .unwrap()
}

/// Uses ability `index` of my creature and says how much life that brought.
#[track_caller]
fn brings(engine: &mut Bench, index: u32, target: Option<ObjectId>) -> i32 {
    let before = life(engine, me());
    let source = doer(engine, me());
    activate(engine, me(), source, index);
    if let Some(target) = target {
        let action = PlayerAction::ChooseTargets {
            objects: vec![target],
            players: Vec::new(),
        };
        engine.apply(me(), action).expect("offered");
    }
    // The one question on the way is who the Ring-bearer is.
    walk_until(engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. }) || e.state().zones.stack_is_empty()
    });
    if let Pending::ChooseCards { player, .. } = engine.pending().clone() {
        let action = PlayerAction::ChooseObjects {
            objects: vec![source],
        };
        engine.apply(player, action).expect("my only creature");
    }
    settle(engine, me());
    life(engine, me()) - before
}

/// CR 701.34a: to choose nobody is to proliferate all the same.
#[test]
fn proliferating_with_no_counter_anywhere() {
    let mut engine = table();
    assert_eq!(brings(&mut engine, PROLIFERATE, None), 1);
}

/// CR 701.17a: one trigger for each card, and only for the player meant.
#[test]
fn each_card_an_opponent_mills() {
    let mut engine = table();
    assert_eq!(brings(&mut engine, MILL, None), 2);
}

/// CR 726.3: the monarch does not become the monarch again.
#[test]
fn becoming_the_monarch_is_heard_once() {
    let mut engine = table();
    assert_eq!(brings(&mut engine, CROWN, None), 1);
    assert_eq!(brings(&mut engine, CROWN, None), 0);
    assert_eq!(
        brings(&mut engine, ONLY_ONCE, None),
        0,
        "an opponent, by an ability that only says \"activate only once\""
    );
    assert_eq!(brings(&mut engine, CROWN, None), 1);
}

/// CR 701.26a: only an untapped permanent is tapped, and mine is none of
/// theirs.
#[test]
fn tapping_an_untapped_creature_of_an_opponent() {
    let mut engine = table();
    let (mine, theirs) = (doer(&engine, me()), doer(&engine, them()));
    assert_eq!(brings(&mut engine, TAP, Some(mine)), 0);
    assert_eq!(brings(&mut engine, TAP, Some(theirs)), 1);
    assert_eq!(brings(&mut engine, TAP, Some(theirs)), 0, "it was tapped");
}

/// CR 701.6a.
#[test]
fn countering_a_spell() {
    let mut engine = table();
    let card = the(&engine, ZoneLocation::Hand(me()), CHANT);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    assert_eq!(brings(&mut engine, COUNTER, Some(card)), 1);
}

/// CR 122.1: three at once are one event, whose number is three, and what
/// an opponent gets or I pay is none.
#[test]
fn getting_energy() {
    let mut engine = table();
    assert_eq!(brings(&mut engine, ENERGY, None), 3);
    assert!(engine.state.pay_energy(me(), 2));
    engine.refresh_offer();
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), 23);
}

/// CR 702.177a: an exhaust ability, and no other that is used only once.
#[test]
fn activating_an_exhaust_ability() {
    let mut engine = table();
    assert_eq!(brings(&mut engine, EXHAUST, None), 1);
    assert_eq!(brings(&mut engine, ONLY_ONCE, None), 0);
}

/// CR 702.112c: it becomes renowned once.
#[test]
fn becoming_renowned() {
    let mut engine = table();
    assert_eq!(brings(&mut engine, RENOWN, None), 1);
    assert_eq!(brings(&mut engine, RENOWN, None), 0);
}

/// CR 701.54a.
#[test]
fn choosing_a_ring_bearer() {
    let mut engine = table();
    assert_eq!(brings(&mut engine, RING, None), 1);
    assert_eq!(brings(&mut engine, RING, None), 1, "the same one again");
}

/// CR 608.2h: counters of both kinds, as the creature last was.
#[test]
fn the_counters_of_what_died() {
    let mut engine = table();
    let theirs = doer(&engine, them());
    assert_eq!(brings(&mut engine, MARK, Some(theirs)), 0);
    assert_eq!(brings(&mut engine, DESTROY, Some(theirs)), 4);
}
