//! "A creature that fought this way": what an instruction to fight leaves for
//! the sentence after it.

use super::*;
use baylee_cards_dsl::{
    Amount, DelayedDuration, DelayedTriggerWhen, Filter, TargetReq, TargetSlot, TargetSpec,
    Trigger, TriggerRemember,
};

const DRIVER: u32 = 99_786;
const WALL: u32 = 99_787;
const OGRE: u32 = 99_788;
const BEAR: u32 = 99_789;

const PERMANENT: TargetSpec = TargetSpec::Object(&Filter::Another);

const FIGHT: u32 = 0;
const DESTROY: u32 = 1;
static DRIVE: &[AbilityDef] = &[
    // "Target creature fights another target creature. Whenever a creature
    // that fought this way dies this turn, you gain 1 life."
    AbilityDef::Activated {
        cost: Cost::FREE,
        effects: &[Effect::CaptureAffected {
            first: &[Effect::Fight {
                fighter: TargetSlot::First,
                foe: TargetSlot::Second,
            }],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::OnTrigger {
                        trigger: &Trigger::Dies(&Filter::This),
                        watch: TriggerRemember::EventObject,
                        duration: DelayedDuration::ThisTurn,
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::EventObject,
                    effects: &[Effect::GainLife {
                        amount: Amount::Fixed(1),
                    }],
                }],
            }],
        }],
        targets: Some(TargetReq::exactly(PERMANENT, 1)),
        second_targets: Some(TargetReq::exactly(PERMANENT, 1)),
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: false,
        zone: baylee_cards_dsl::ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    },
    free(
        &[Effect::Destroy {
            target: PERMANENT,
            no_regen: false,
        }],
        Some(TargetReq::exactly(PERMANENT, 1)),
    ),
];

fn table(seed: u64) -> Bench {
    table_at(baylee_core::preset::RULES_REVISION, seed)
}

fn table_at(revision: u16, seed: u64) -> Bench {
    let plain = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let cards = vec![
        plain(DRIVER, face("Driver", "{0}", TypeSet::ARTIFACT), DRIVE),
        plain(WALL, creature_face("Wall", "{0}", 0, 9), &[]),
        plain(OGRE, creature_face("Ogre", "{0}", 4, 4), &[]),
        plain(BEAR, creature_face("Bear", "{0}", 2, 2), &[]),
    ];
    let mut engine = bench_at(
        revision,
        seed,
        cards,
        [Seat::with(&[DRIVER, WALL, BEAR]), Seat::with(&[OGRE])],
    );
    to_main(&mut engine, me());
    engine
}

fn aim(engine: &mut Bench, ability: u32, targets: &[u32]) {
    let driver = the(engine, ZoneLocation::Battlefield, DRIVER);
    activate(engine, me(), driver, ability);
    for &target in targets {
        let target = the(engine, ZoneLocation::Battlefield, target);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![target],
                    players: vec![],
                },
            )
            .expect("the creature is a target");
    }
}

/// The 0/9 dealt no damage and died of something else: it fought all the
/// same. The bear did not fight.
#[test]
fn both_creatures_fought_whatever_they_dealt() {
    let mut engine = table(831);
    let before = life(&engine, me());
    aim(&mut engine, FIGHT, &[WALL, OGRE]);
    settle(&mut engine, me());
    for (dies, gained) in [(BEAR, 0), (WALL, 1), (OGRE, 2)] {
        aim(&mut engine, DESTROY, &[dies]);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + gained, "after {dies}");
    }
}

/// A creature whose foe is gone does not fight (CR 701.14b).
#[test]
fn a_creature_without_a_foe_did_not_fight() {
    let mut engine = table(832);
    let before = life(&engine, me());
    aim(&mut engine, FIGHT, &[WALL, OGRE]);
    aim(&mut engine, DESTROY, &[OGRE]);
    settle(&mut engine, me());
    aim(&mut engine, DESTROY, &[WALL]);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), before);
}

/// Before rules revision 6 only the creature that was dealt damage was
/// remembered, and records from then play as they did.
#[test]
fn older_games_remember_who_was_dealt_damage() {
    let mut engine = table_at(5, 833);
    let before = life(&engine, me());
    aim(&mut engine, FIGHT, &[WALL, OGRE]);
    settle(&mut engine, me());
    for (dies, gained) in [(OGRE, 0), (WALL, 1)] {
        aim(&mut engine, DESTROY, &[dies]);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), before + gained, "after {dies}");
    }
}
