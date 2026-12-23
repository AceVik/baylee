//! "When the creature an opponent controls dies this turn" of the second of
//! two targets (CR 603.7c), played by a card nobody printed: the death of
//! the first target is not what it waits for.

use super::*;
use baylee_cards_dsl::{
    Amount, DelayedDuration, DelayedTriggerWhen, Filter, TargetSpec, Trigger, TriggerRemember,
    spell,
};

const FEUD: u32 = 7603;
const OGRE: u32 = 7604;
const IMP: u32 = 7605;

const MINE: TargetSpec =
    TargetSpec::Object(&Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]));
const THEIRS: TargetSpec = TargetSpec::Object(&Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByOpponent,
]));
const HIT: Effect = Effect::DealDamage {
    target: TargetSpec::Object(&Filter::Any),
    amount: Amount::Fixed(3),
};
static FEUD_ABILITIES: &[AbilityDef] = &[spell!(
    &[
        HIT,
        Effect::WithSecondTarget(&[HIT]),
        Effect::WithSecondTarget(&[Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::OnTrigger {
                trigger: &Trigger::Dies(&Filter::This),
                watch: TriggerRemember::FirstTarget,
                duration: DelayedDuration::OneShotThisTurn,
            },
            condition: None,
            targets: None,
            remember: TriggerRemember::None,
            effects: &[Effect::gain_life(5)],
        }]),
    ],
    targets = Some(TargetReq::one(MINE)),
    second_targets = Some(TargetReq::one(THEIRS))
)];

fn life_after(mine: u32, theirs: u32) -> i32 {
    let body = |index, name, size| {
        card(
            index,
            creature_face(name, "{0}", size, size),
            KeywordSet::EMPTY,
            &[],
        )
    };
    let mut engine = bench_now(
        7_603,
        vec![
            card(
                FEUD,
                face("Feud", "{0}", TypeSet::SORCERY),
                KeywordSet::EMPTY,
                FEUD_ABILITIES,
            ),
            body(OGRE, "Ogre", 5),
            body(IMP, "Imp", 1),
        ],
        [
            Seat::with(&[mine]).holding(&[FEUD]).at(20),
            Seat::with(&[theirs]).at(20),
        ],
    );
    to_main(&mut engine, me());
    let feud = the(&engine, ZoneLocation::Hand(me()), FEUD);
    engine
        .apply(me(), PlayerAction::CastSpell { card: feud })
        .expect("castable");
    for _ in 0..2 {
        let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
            break;
        };
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: options[..1].to_vec(),
                    players: vec![],
                },
            )
            .expect("the only creature there");
    }
    settle(&mut engine, me());
    life(&engine, me())
}

#[test]
fn only_the_second_target_is_waited_for() {
    assert_eq!(life_after(OGRE, IMP), 25);
    assert_eq!(life_after(IMP, OGRE), 20);
}
