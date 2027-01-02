//! "When you cycle this card, … X …" on a card with cycling {X}: the X its
//! cycling ability was activated with (CR 107.3e).

use super::*;
use baylee_cards_dsl::{
    ActivationZone, Amount, Filter, TargetSpec, Trigger, activated, cost, triggered,
};

/// "Cycling {X}{1}. When you cycle this card, destroy up to X target
/// artifacts and you gain X life." A 0/1 for {0}.
const ELITE: u32 = 9769;
/// "Cycling {X}. When you cycle this card, destroy up to one target artifact
/// with mana value X."
const SNIPER: u32 = 9770;
const TRINKET: u32 = 9771;
const ENGINE: u32 = 9772;

static OF_X: Filter = Filter::And(&[
    Filter::HasType(TypeSet::ARTIFACT),
    Filter::CmcEqualsAmount(&Amount::EventAmount),
]);
static ELITE_ABILITIES: &[AbilityDef] = &[
    activated!(
        cost!("{X}{1}", DiscardSelf),
        &[Effect::draw(1)],
        zone = ActivationZone::Hand
    ),
    triggered!(
        Trigger::CycledThis,
        &[
            Effect::destroy(TargetSpec::Object(&Filter::HasType(TypeSet::ARTIFACT))),
            Effect::GainLife {
                amount: Amount::EventAmount,
            },
        ],
        targets = Some(TargetReq::up_to_amount(
            TargetSpec::Object(&Filter::HasType(TypeSet::ARTIFACT)),
            &Amount::EventAmount
        ))
    ),
];
static SNIPER_ABILITIES: &[AbilityDef] = &[
    activated!(
        cost!("{X}", DiscardSelf),
        &[Effect::draw(1)],
        zone = ActivationZone::Hand
    ),
    triggered!(
        Trigger::CycledThis,
        &[Effect::destroy(TargetSpec::Object(&OF_X))],
        targets = Some(TargetReq::up_to(TargetSpec::Object(&OF_X), 1))
    ),
];

/// Cycles `index` for `x` with five artifacts of theirs about, and comes as
/// far as the trigger's targets.
fn cycled(revision: u16, index: u32, x: u32) -> (Bench, Vec<ObjectId>, Vec<ObjectId>) {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut engine = bench_at(
        revision,
        3_523,
        vec![
            of(ELITE, creature_face("Elite", "{0}", 0, 1), ELITE_ABILITIES),
            of(
                SNIPER,
                creature_face("Sniper", "{0}", 0, 1),
                SNIPER_ABILITIES,
            ),
            of(TRINKET, face("Trinket", "{0}", TypeSet::ARTIFACT), &[]),
            of(ENGINE, face("Engine", "{2}", TypeSet::ARTIFACT), &[]),
        ],
        [
            Seat::default().holding(&[index]),
            Seat::with(&[TRINKET, TRINKET, TRINKET, ENGINE, ENGINE]),
        ],
    );
    to_main(&mut engine, me());
    let trinkets = objects(&engine, ZoneLocation::Battlefield, TRINKET);
    let engines = objects(&engine, ZoneLocation::Battlefield, ENGINE);
    add_pool(
        &mut engine,
        me(),
        baylee_core::mana::ManaColor::Colorless,
        4,
    );
    let source = the(&engine, ZoneLocation::Hand(me()), index);
    activate(&mut engine, me(), source, 0);
    engine
        .apply(me(), PlayerAction::ChooseNumber(x))
        .expect("X is asked for");
    (engine, trinkets, engines)
}

fn targets(engine: &Bench) -> (Vec<ObjectId>, u32) {
    match engine.pending() {
        Pending::ChooseTargets { options, max, .. } => (options.clone(), *max),
        other => panic!("targets are chosen: {other:?}"),
    }
}

#[test]
fn as_many_targets_and_as_much_life_as_it_was_cycled_for() {
    let (mut engine, trinkets, _) = cycled(baylee_core::preset::RULES_REVISION, ELITE, 2);
    let before = life(&engine, me());
    assert_eq!(targets(&engine).1, 2);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: trinkets[..2].to_vec(),
                players: Vec::new(),
            },
        )
        .expect("two of them");
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before + 2);
    assert_eq!(
        objects(&engine, ZoneLocation::Battlefield, TRINKET),
        trinkets[2..]
    );
}

#[test]
fn a_target_is_measured_by_the_x_it_was_cycled_for() {
    let (engine, _, mut engines) = cycled(baylee_core::preset::RULES_REVISION, SNIPER, 2);
    let mut offered = targets(&engine).0;
    offered.sort_unstable();
    engines.sort_unstable();
    assert_eq!(offered, engines);
    // Nought is an X like any other.
    let (engine, mut trinkets, _) = cycled(baylee_core::preset::RULES_REVISION, SNIPER, 0);
    let mut offered = targets(&engine).0;
    offered.sort_unstable();
    trinkets.sort_unstable();
    assert_eq!(offered, trinkets);
}

/// A target was measured by 0 before the number of the event reached it.
#[test]
fn an_old_game_offers_the_targets_it_offered() {
    let (engine, mut trinkets, _) = cycled(9, SNIPER, 2);
    let mut offered = targets(&engine).0;
    offered.sort_unstable();
    trinkets.sort_unstable();
    assert_eq!(offered, trinkets);
}
