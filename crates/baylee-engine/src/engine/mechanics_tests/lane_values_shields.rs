//! "Prevent the next 3 damage that would be dealt to any target this turn.
//! You gain life equal to the damage prevented this way" and "for each 1
//! damage prevented this way, put a +1/+1 counter on that creature"
//! (`Effect::PreventNextAmountWithThen`, CR 615.5, 615.7).

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, DamageRider, Filter, PlayerRel, TargetSpec, ThisWay, activated,
};

const WARD: u32 = 99_910;
const BEAR: u32 = 99_911;

const LIFE: u32 = 0;
const GROW: u32 = 1;
const PING: u32 = 2;
const BOLT: u32 = 3;
const HARD: u32 = 4;

const PREVENTED: Amount = Amount::ThisWay(ThisWay::DamagePrevented);

static WARDS: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[Effect::PreventNextAmountWithThen {
            target: TargetSpec::Player(PlayerRel::You),
            amount: Amount::Fixed(3),
            then: DamageRider::new(&[Effect::GainLife { amount: PREVENTED }]),
        }]
    ),
    activated!(
        Cost::FREE,
        &[Effect::PreventNextAmountWithThen {
            target: TargetSpec::Object(&Filter::CREATURE),
            amount: Amount::Fixed(3),
            then: DamageRider::new(&[Effect::AddCounterDamagedObject {
                kind: CounterKind::P1P1,
                amount: PREVENTED,
            }]),
        }],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),
    activated!(
        Cost::FREE,
        &[Effect::DealDamage {
            target: TargetSpec::Player(PlayerRel::EachPlayer),
            amount: Amount::Fixed(2),
        }]
    ),
    activated!(
        Cost::FREE,
        &[Effect::DealDamage {
            target: TargetSpec::Object(&Filter::CREATURE),
            amount: Amount::Fixed(4),
        }],
        target = Some(TargetSpec::Object(&Filter::CREATURE))
    ),
    activated!(
        Cost::FREE,
        &[Effect::DealDamageWithoutPrevention {
            target: TargetSpec::Player(PlayerRel::You),
            amount: Amount::Fixed(2),
        }]
    ),
];

fn board(seed: u64) -> Bench {
    let none = KeywordSet::EMPTY;
    let cards = vec![
        card(WARD, face("Ward", "{0}", TypeSet::ARTIFACT), none, WARDS),
        card(BEAR, creature_face("Bear", "{1}{G}", 2, 2), none, &[]),
    ];
    let mut engine = bench(seed, cards, [Seat::with(&[WARD]), Seat::with(&[BEAR])]);
    to_main(&mut engine, me());
    engine
}

fn uses(engine: &mut Bench, ability: u32, targets: &[ObjectId]) {
    let ward = the(engine, ZoneLocation::Battlefield, WARD);
    activate(engine, me(), ward, ability);
    if !targets.is_empty() {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: targets.to_vec(),
                    players: vec![],
                },
            )
            .expect("a legal target");
    }
    settle(engine, me());
}

#[test]
fn each_prevention_gives_the_life_it_prevented_until_the_shield_is_used_up() {
    let mut engine = board(900);
    let before = [life(&engine, me()), life(&engine, them())];
    let bare = engine.snapshot_hash();
    uses(&mut engine, LIFE, &[]);
    assert_ne!(engine.snapshot_hash(), bare, "the shield is in the hash");
    uses(&mut engine, PING, &[]);
    assert_eq!(life(&engine, me()), before[0] + 2, "2 prevented");
    assert_eq!(life(&engine, them()), before[1] - 2, "no shield there");
    uses(&mut engine, PING, &[]);
    assert_eq!(life(&engine, me()), before[0] + 2, "1 prevented, 1 dealt");
    uses(&mut engine, PING, &[]);
    assert_eq!(life(&engine, me()), before[0], "it is used up");
}

#[test]
fn damage_that_cannot_be_prevented_gives_nothing() {
    let mut engine = board(901);
    let before = life(&engine, me());
    uses(&mut engine, LIFE, &[]);
    uses(&mut engine, HARD, &[]);
    assert_eq!(life(&engine, me()), before - 2);
    uses(&mut engine, PING, &[]);
    assert_eq!(life(&engine, me()), before, "the shield is still whole");
}

#[test]
fn the_shielded_creature_gets_the_counters() {
    let mut engine = board(902);
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    uses(&mut engine, GROW, &[bear]);
    uses(&mut engine, BOLT, &[bear]);
    let object = engine.state().object(bear).expect("a 5/5 with 1 damage");
    assert_eq!(object.zone, crate::zone::Zone::Battlefield);
    assert_eq!(object.counters.get(CounterKind::P1P1), 3);
    assert_eq!(object.damage, 1);
    uses(&mut engine, BOLT, &[bear]);
    let gone = engine.state().object(bear);
    assert!(
        gone.is_none_or(|o| o.zone != crate::zone::Zone::Battlefield),
        "no shield is left: 5 damage on a 5/5"
    );
}
