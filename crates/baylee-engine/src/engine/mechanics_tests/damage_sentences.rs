//! One sentence of damage is one event, however many instructions spell it
//! (CR 120.4, 608.2c): the parts are counted before any is dealt, and
//! "whenever … deals damage" sees them once.

use super::*;
use baylee_cards_dsl::{Amount, Filter, PlayerRel, TargetSpec, Trigger, triggered};
use baylee_core::preset::RULES_REVISION;

const BURNER: u32 = 99_740;
const HERD: u32 = 99_741;
const SCARRED: u32 = 99_742;
const CALLER: u32 = 99_743;
const BEAR: u32 = 99_744;

const fn hit(amount: Amount, target: TargetSpec) -> Effect {
    Effect::DealDamage { amount, target }
}
const TWO: Amount = Amount::Fixed(2);
const TARGET_PLAYER: TargetSpec = TargetSpec::AnyPlayer;
/// Gains its controller a life each time the source deals damage.
const FEELS: AbilityDef = triggered!(
    Trigger::DealsDamage(&Filter::This),
    &[Effect::GainLife {
        amount: Amount::Fixed(1)
    }]
);
/// The Burner's abilities, by index.
const PLAYER_AND_CREATURES: u32 = 1;
const TARGET_AND_ME: u32 = 2;
const TWO_SENTENCES: u32 = 3;
const HOW_MUCH_WAS_DEALT: u32 = 4;
const AN_ADDITIONAL_ONE: u32 = 5;
static BURNS: &[AbilityDef] = &[
    FEELS,
    // "It deals 2 damage to target player and each creature."
    free(
        &[
            hit(TWO, TARGET_PLAYER),
            Effect::DealDamageEach {
                amount: TWO,
                filter: &OTHERS,
            },
        ],
        Some(TargetReq::one(TARGET_PLAYER)),
    ),
    // "It deals 2 damage to target player and 3 damage to you."
    free(
        &[
            hit(TWO, TARGET_PLAYER),
            hit(Amount::Fixed(3), TargetSpec::Player(PlayerRel::You)),
        ],
        Some(TargetReq::one(TARGET_PLAYER)),
    ),
    // "It deals 2 damage to target player. It deals 3 damage to you."
    free(
        &[
            hit(TWO, TARGET_PLAYER),
            Effect::Sequence(&[hit(Amount::Fixed(3), TargetSpec::Player(PlayerRel::You))]),
        ],
        Some(TargetReq::one(TARGET_PLAYER)),
    ),
    // "It deals 2 damage to target player. It deals that much damage to you."
    free(
        &[
            hit(TWO, TARGET_PLAYER),
            hit(
                Amount::ThisWay(baylee_cards_dsl::ThisWay::DamageDealt),
                TargetSpec::Player(PlayerRel::You),
            ),
        ],
        Some(TargetReq::one(TARGET_PLAYER)),
    ),
    // "It deals 1 damage to each creature and an additional 1 damage to each
    // creature you control."
    free(
        &[
            Effect::DealDamageEach {
                amount: Amount::Fixed(1),
                filter: &OTHERS,
            },
            Effect::DealDamageEach {
                amount: Amount::Fixed(1),
                filter: &OTHERS_OF_MINE,
            },
        ],
        None,
    ),
    // "It deals 2 damage to target creature and 3 damage to target player."
    AbilityDef::Activated {
        cost: Cost::FREE,
        effects: &[
            hit(TWO, TARGET_CREATURE),
            Effect::WithSecondTarget(&[hit(Amount::Fixed(3), TARGET_PLAYER)]),
        ],
        targets: Some(TargetReq::one(TARGET_CREATURE)),
        second_targets: Some(TargetReq::one(TARGET_PLAYER)),
        third_targets: None,
        timing: ActivationTiming::InstantSpeed,
        mana_ability: false,
        zone: ActivationZone::Battlefield,
        limit: ActivationLimit::Unlimited,
        x_value: baylee_cards_dsl::ActivationX::Any,
        cost_reduction: None,
    },
    // "It deals 5 damage to you. It deals damage equal to your life total to
    // target player."
    free(
        &[
            hit(Amount::Fixed(5), TargetSpec::Player(PlayerRel::You)),
            hit(MY_LIFE, TARGET_PLAYER),
        ],
        Some(TargetReq::one(TARGET_PLAYER)),
    ),
    // "It deals damage equal to half your life total, rounded down, to you
    // and target player."
    free(
        &[
            hit(HALF_MY_LIFE, TargetSpec::Player(PlayerRel::You)),
            hit(HALF_MY_LIFE, TARGET_PLAYER),
        ],
        Some(TargetReq::one(TARGET_PLAYER)),
    ),
];
const TWO_TARGETS: u32 = 6;
const THEN_MY_LIFE: u32 = 7;
const HALF_MY_LIFE_TO_BOTH: u32 = 8;
const MY_LIFE: Amount = Amount::LifeTotal(PlayerRel::You);
const HALF_MY_LIFE: Amount = Amount::Half {
    base: &MY_LIFE,
    round_up: false,
};
const TARGET_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
static OTHERS: Filter = Filter::And(&[Filter::CREATURE, Filter::Not(&Filter::This)]);
static OTHERS_OF_MINE: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::Not(&Filter::This)]);

/// "Each creature you control deals damage equal to its power to target
/// creature."
static CALLS: &[AbilityDef] = &[
    free(
        &[Effect::ForEachMatching {
            filter: &Filter::YOUR_CREATURE,
            effects: &[Effect::EventObjectDealsDamageEqualToPower {
                target: TargetSpec::Object(&Filter::CREATURE),
            }],
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
    // "Each creature deals damage to itself equal to its power."
    free(
        &[Effect::ForEachMatching {
            filter: &Filter::CREATURE,
            effects: &[Effect::EventObjectDealsDamageEqualToPower {
                target: TargetSpec::EventObject,
            }],
        }],
        None,
    ),
    // "Target creature deals damage equal to its power to each other creature
    // and each opponent."
    free(
        &[Effect::ForEachTarget {
            effects: &[Effect::EventObjectDealsDamageEach {
                amount: Amount::EventPower,
                filter: &Filter::CREATURE,
                players: Some(PlayerRel::EachOpponent),
                exclude_event_object: true,
            }],
        }],
        Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
    ),
];
const TO_ITSELF: u32 = 1;
const TARGET_TO_THE_OTHERS: u32 = 2;
static SCARS: &[AbilityDef] = &[triggered!(
    Trigger::DealtDamage(&Filter::This),
    &[Effect::GainLife {
        amount: Amount::EventAmount
    }]
)];

fn cards() -> Vec<&'static CardDef> {
    let creature = |index, name, power, toughness, abilities| {
        card(
            index,
            creature_face(name, "{0}", power, toughness),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    vec![
        creature(BURNER, "Burner", 1, 9, BURNS),
        creature(HERD, "Herd", 3, 3, &[]),
        creature(SCARRED, "Scarred", 0, 20, SCARS),
        creature(BEAR, "Bear", 2, 9, &[]),
        card(
            CALLER,
            face("Caller", "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            CALLS,
        ),
    ]
}

fn board(revision: u16, mine: &[u32], theirs: &[u32]) -> Bench {
    let seats = [Seat::with(mine), Seat::with(theirs)];
    let mut engine = bench_at(revision, 741, cards(), seats);
    to_main(&mut engine, me());
    engine
}

fn use_it(
    engine: &mut Bench,
    index: u32,
    ability: u32,
    objects: &[ObjectId],
    players: &[PlayerId],
) {
    let source = the(engine, ZoneLocation::Battlefield, index);
    activate(engine, me(), source, ability);
    if matches!(engine.pending(), Pending::ChooseTargets { .. }) {
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: objects.to_vec(),
                    players: players.to_vec(),
                },
            )
            .expect("a target it offered");
    }
    settle(engine, me());
}

fn marked(engine: &Bench, index: u32) -> u16 {
    let id = the(engine, ZoneLocation::Battlefield, index);
    engine.state().object(id).expect("in play").damage
}

#[test]
fn the_parts_of_one_sentence_are_dealt_together() {
    for (revision, events) in [(5, 2), (RULES_REVISION, 1)] {
        let mut engine = board(revision, &[BURNER], &[BEAR]);
        use_it(&mut engine, BURNER, PLAYER_AND_CREATURES, &[], &[them()]);
        assert_eq!((life(&engine, them()), marked(&engine, BEAR)), (18, 2));
        assert_eq!(life(&engine, me()), 20 + events, "revision {revision}");
        use_it(&mut engine, BURNER, TARGET_AND_ME, &[], &[them()]);
        assert_eq!(life(&engine, them()), 16);
        assert_eq!(
            life(&engine, me()),
            20 + 2 * events - 3,
            "revision {revision}"
        );
    }
}

/// Each part has a target of its own, and the sentence is still one event.
#[test]
fn two_targets_of_one_sentence_are_dealt_damage_together() {
    for (revision, events) in [(5, 2), (RULES_REVISION, 1)] {
        let mut engine = board(revision, &[BURNER], &[BEAR]);
        let burner = the(&engine, ZoneLocation::Battlefield, BURNER);
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        activate(&mut engine, me(), burner, TWO_TARGETS);
        for _ in 0..2 {
            let Pending::ChooseTargets { options, .. } = engine.pending() else {
                break;
            };
            let (objects, players) = if options.contains(&bear) {
                (vec![bear], vec![])
            } else {
                (vec![], vec![them()])
            };
            engine
                .apply(me(), PlayerAction::ChooseTargets { objects, players })
                .expect("a target it offered");
        }
        settle(&mut engine, me());
        assert_eq!((life(&engine, them()), marked(&engine, BEAR)), (17, 2));
        assert_eq!(life(&engine, me()), 20 + events, "revision {revision}");
    }
}

/// Two sentences stay two events, and an amount that reads the first is only
/// known after it.
#[test]
fn a_second_sentence_is_a_second_event() {
    for revision in [5, RULES_REVISION] {
        for (ability, to_me) in [(TWO_SENTENCES, 3), (HOW_MUCH_WAS_DEALT, 2)] {
            let mut engine = board(revision, &[BURNER], &[]);
            use_it(&mut engine, BURNER, ability, &[], &[them()]);
            assert_eq!(life(&engine, them()), 18);
            assert_eq!(life(&engine, me()), 20 + 2 - to_me, "{revision}: {ability}");
        }
    }
}

/// CR 608.2h: an amount the first sentence changes is read after it, and one
/// amount printed for both parts is read once, before either.
#[test]
fn an_amount_damage_changes_is_read_when_its_sentence_is_reached() {
    for revision in [5, RULES_REVISION] {
        let mut engine = board(revision, &[BURNER], &[]);
        use_it(&mut engine, BURNER, THEN_MY_LIFE, &[], &[them()]);
        assert_eq!(life(&engine, them()), 20 - 15, "revision {revision}");
        assert_eq!(life(&engine, me()), 20 - 5 + 2, "revision {revision}");
    }
    let mut engine = board(RULES_REVISION, &[BURNER], &[]);
    use_it(&mut engine, BURNER, HALF_MY_LIFE_TO_BOTH, &[], &[them()]);
    assert_eq!(life(&engine, them()), 10);
    assert_eq!(life(&engine, me()), 10 + 1);
}

/// "An additional 1 damage" is one amount from one source.
#[test]
fn an_additional_amount_is_part_of_the_same_damage() {
    for (revision, times) in [(5, 3), (RULES_REVISION, 1)] {
        let mut engine = board(revision, &[BURNER, SCARRED], &[BEAR]);
        use_it(&mut engine, BURNER, AN_ADDITIONAL_ONE, &[], &[]);
        assert_eq!((marked(&engine, SCARRED), marked(&engine, BEAR)), (2, 1));
        // The Scarred gains what it was dealt; the Burner one for each event.
        assert_eq!(life(&engine, me()), 20 + 2 + times, "revision {revision}");
    }
}

/// CR 120.4: three creatures that each deal damage deal it at once, so the
/// creature is dealt damage once.
#[test]
fn creatures_that_each_deal_damage_deal_it_together() {
    for (revision, triggers) in [(5, 3), (RULES_REVISION, 1)] {
        let mut engine = board(revision, &[CALLER, HERD, HERD, BEAR], &[SCARRED]);
        let scarred = the(&engine, ZoneLocation::Battlefield, SCARRED);
        let caller = the(&engine, ZoneLocation::Battlefield, CALLER);
        activate(&mut engine, me(), caller, 0);
        engine
            .apply(
                me(),
                PlayerAction::ChooseTargets {
                    objects: vec![scarred],
                    players: vec![],
                },
            )
            .expect("a target it offered");
        walk_until(&mut engine, |e| triggered(e, scarred) > 0);
        assert_eq!(triggered(&engine, scarred), triggers, "revision {revision}");
        settle(&mut engine, me());
        assert_eq!(marked(&engine, SCARRED), 8);
        assert_eq!(life(&engine, them()), 28);
    }
}

/// No creature to deal damage: nothing happens and nothing hangs.
#[test]
fn an_iteration_over_nothing_deals_nothing() {
    let mut engine = board(RULES_REVISION, &[CALLER], &[SCARRED]);
    let scarred = the(&engine, ZoneLocation::Battlefield, SCARRED);
    use_it(&mut engine, CALLER, 0, &[scarred], &[]);
    assert_eq!((marked(&engine, SCARRED), life(&engine, them())), (0, 20));
}

/// Each creature is the source of its own damage, and all of it is one event:
/// the Herd dies of its own power and still counts.
#[test]
fn each_creature_deals_damage_to_itself() {
    let mut engine = board(RULES_REVISION, &[CALLER, HERD, BURNER], &[BEAR, SCARRED]);
    use_it(&mut engine, CALLER, TO_ITSELF, &[], &[]);
    let herd = objects(&engine, ZoneLocation::Battlefield, HERD);
    assert_eq!(herd.len(), 0, "3 damage to a 3/3");
    let dealt = [BURNER, BEAR, SCARRED].map(|index| marked(&engine, index));
    assert_eq!(dealt, [1, 2, 0]);
    // The Burner felt itself deal damage once.
    assert_eq!(life(&engine, me()), 21);
}

/// The target deals the damage, not the source of the ability, to everything
/// but itself, once.
#[test]
fn a_target_deals_damage_to_the_others_and_the_opponents() {
    let mut engine = board(RULES_REVISION, &[CALLER, BURNER, HERD], &[BEAR, SCARRED]);
    let burner = the(&engine, ZoneLocation::Battlefield, BURNER);
    use_it(&mut engine, CALLER, TARGET_TO_THE_OTHERS, &[burner], &[]);
    let dealt = [BURNER, HERD, BEAR, SCARRED].map(|index| marked(&engine, index));
    assert_eq!(dealt, [0, 1, 1, 1]);
    assert_eq!(
        life(&engine, them()),
        20 - 1 + 1,
        "dealt 1, and the Scarred gained 1"
    );
    assert_eq!(life(&engine, me()), 21, "the Burner dealt damage once");
}
