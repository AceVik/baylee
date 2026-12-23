//! Damage whose recipient follows from an attack or from what is lethal, and
//! fights of a creature that is neither the source nor a target:
//! `Effect::DealDamageToAttackedBy`, `Effect::DealDamageExcessToController`,
//! `TargetSlot::Attached` and `TargetSlot::EventObject`.

use super::*;
use baylee_cards_dsl::{
    Amount, CounterKind, Filter, TargetSlot, TargetSpec, Trigger, activated, triggered,
};
use baylee_core::ids::Defender;

const STING: u32 = 99_760;
const LANCE: u32 = 99_761;
const RAIDER: u32 = 99_762;
const SCOUT: u32 = 99_763;
const WALKER: u32 = 99_764;
const SIEGE: u32 = 99_765;
const TOOLS: u32 = 99_766;
const VENOM: u32 = 99_767;
const BEAR: u32 = 99_768;
const TUSKER: u32 = 99_769;
const HARNESS: u32 = 99_770;
const PIT: u32 = 99_771;

const A_CREATURE: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
const A_PLANESWALKER: TargetSpec = TargetSpec::Object(&Filter::PLANESWALKER);

const fn attacked(attacker: TargetSlot, by_attacker: bool) -> Effect {
    Effect::DealDamageToAttackedBy {
        attacker,
        by_attacker,
        amount: Amount::Fixed(1),
    }
}

/// "Whenever a creature you control attacks, this deals 1 damage to the
/// player or planeswalker it's attacking."
static STINGS: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&Filter::YOUR_CREATURE),
    &[attacked(TargetSlot::EventObject, false)]
)];
/// The same, with that creature dealing it.
static LANCES: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&Filter::YOUR_CREATURE),
    &[attacked(TargetSlot::EventObject, true)]
)];
/// "Whenever this creature attacks, it deals 1 damage to …"
static SCOUTS: &[AbilityDef] = &[triggered!(
    Trigger::Attacks(&Filter::This),
    &[attacked(TargetSlot::This, false)]
)];

const DESTROY_ANY: u32 = 0;
const OVERFLOW: u32 = 1;
const GORE: u32 = 2;
const PRICK: u32 = 3;
const LOYAL_BLOW: u32 = 4;
const BITE_BACK: u32 = 5;
const PRICK_WALKER: u32 = 6;
const BLINK: u32 = 7;
const ANY_PERMANENT: TargetSpec = TargetSpec::Object(&Filter::Any);
/// "4 damage to target creature. Excess damage is dealt to that creature's
/// controller instead."
static OVERFLOWS: Effect = Effect::DealDamageExcessToController {
    dealer: TargetSlot::This,
    to: TargetSlot::First,
    amount: Amount::Fixed(4),
    only_with_trample: false,
};
static TOOL_KIT: &[AbilityDef] = &[
    activated!(
        Cost::FREE,
        &[Effect::destroy(ANY_PERMANENT)],
        target = Some(ANY_PERMANENT)
    ),
    activated!(Cost::FREE, &[OVERFLOWS], target = Some(A_CREATURE)),
    activated!(
        Cost::FREE,
        &[Effect::DealDamageExcessToController {
            dealer: TargetSlot::First,
            to: TargetSlot::Second,
            amount: Amount::TargetPower,
            only_with_trample: true,
        }],
        target = Some(A_CREATURE),
        second_targets = Some(TargetReq::one(A_CREATURE))
    ),
    activated!(
        Cost::FREE,
        &[Effect::DealDamage {
            amount: Amount::Fixed(1),
            target: A_CREATURE,
        }],
        target = Some(A_CREATURE)
    ),
    // "Target planeswalker deals damage equal to its loyalty to target
    // creature."
    activated!(
        Cost::FREE,
        &[Effect::ForEachTarget {
            effects: &[Effect::WithSecondTarget(&[
                Effect::EventObjectDealsDamage {
                    amount: Amount::EventCounters(CounterKind::Loyalty),
                    target: A_CREATURE,
                }
            ])],
        }],
        target = Some(A_PLANESWALKER),
        second_targets = Some(TargetReq::one(A_CREATURE))
    ),
    // "[About target creature.] Another target creature deals damage equal to
    // its power to it."
    activated!(
        Cost::FREE,
        &[Effect::DamageEqualToPower {
            dealer: TargetSlot::Second,
            to: TargetSlot::First,
        }],
        target = Some(A_CREATURE),
        second_targets = Some(TargetReq::one(A_CREATURE))
    ),
    activated!(
        Cost::FREE,
        &[Effect::DealDamage {
            amount: Amount::Fixed(1),
            target: A_PLANESWALKER,
        }],
        target = Some(A_PLANESWALKER)
    ),
    activated!(
        Cost::FREE,
        &[Effect::blink_to_owner(A_CREATURE)],
        target = Some(A_CREATURE)
    ),
];
static VENOMS: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[OVERFLOWS],
    target = Some(A_CREATURE)
)];
static HARNESSES: &[AbilityDef] = &[activated!(
    Cost::FREE,
    &[Effect::Fight {
        fighter: TargetSlot::Attached,
        foe: TargetSlot::First,
    }],
    target = Some(A_CREATURE)
)];
static PITS: &[AbilityDef] = &[triggered!(
    Trigger::EntersBattlefield(&Filter::YOUR_CREATURE),
    &[Effect::Fight {
        fighter: TargetSlot::EventObject,
        foe: TargetSlot::First,
    }],
    targets = Some(TargetReq::one(A_CREATURE))
)];

fn board(seed: u64, mine: &[u32], theirs: &[u32]) -> Bench {
    let walker = FaceDef {
        loyalty: Some(5),
        ..face("Walker", "{0}", TypeSet::PLANESWALKER)
    };
    let siege = FaceDef {
        defense: Some(5),
        subtypes: &[baylee_core::generated::subtypes::battle::SIEGE],
        ..face("Siege", "{0}", TypeSet::BATTLE)
    };
    let harness = FaceDef {
        subtypes: &[baylee_core::generated::subtypes::artifact::EQUIPMENT],
        ..face("Harness", "{0}", TypeSet::ARTIFACT)
    };
    let thing = |index, name, types, keywords, abilities| {
        card(index, face(name, "{0}", types), keywords, abilities)
    };
    let none = KeywordSet::EMPTY;
    let cards = vec![
        thing(STING, "Sting", TypeSet::ENCHANTMENT, none, STINGS),
        thing(LANCE, "Lance", TypeSet::ENCHANTMENT, none, LANCES),
        thing(TOOLS, "Tools", TypeSet::ARTIFACT, none, TOOL_KIT),
        thing(
            VENOM,
            "Venom",
            TypeSet::ARTIFACT,
            KeywordSet::DEATHTOUCH,
            VENOMS,
        ),
        card(HARNESS, harness, none, HARNESSES),
        thing(PIT, "Pit", TypeSet::ENCHANTMENT, none, PITS),
        card(WALKER, walker, none, &[]),
        card(SIEGE, siege, none, &[]),
        card(
            RAIDER,
            creature_face("Raider", "{0}", 0, 3),
            KeywordSet::HASTE.union(KeywordSet::LIFELINK),
            &[],
        ),
        card(
            SCOUT,
            creature_face("Scout", "{0}", 0, 3),
            KeywordSet::HASTE,
            SCOUTS,
        ),
        card(BEAR, creature_face("Bear", "{0}", 3, 3), none, &[]),
        card(
            TUSKER,
            creature_face("Tusker", "{0}", 5, 5),
            KeywordSet::TRAMPLE,
            &[],
        ),
    ];
    let mut engine = bench(
        seed,
        cards,
        [Seat::with(mine).holding(&[TUSKER]), Seat::with(theirs)],
    );
    to_main(&mut engine, me());
    engine
}

fn on_board(engine: &Bench, index: u32) -> ObjectId {
    the(engine, ZoneLocation::Battlefield, index)
}

fn attack(engine: &mut Bench, attackers: Vec<(ObjectId, Defender)>) {
    walk_until(
        engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == me()),
    );
    engine
        .apply(me(), PlayerAction::DeclareAttackers { attackers })
        .expect("a legal attack");
}

fn aim(engine: &mut Bench, object: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![object],
                players: vec![],
            },
        )
        .expect("a legal target");
}

fn use_on(engine: &mut Bench, tool: u32, ability: u32, targets: &[ObjectId]) {
    let tool = on_board(engine, tool);
    activate(engine, me(), tool, ability);
    for &target in targets {
        aim(engine, target);
    }
}

fn loyalty(engine: &Bench, walker: ObjectId) -> u16 {
    engine
        .state()
        .object(walker)
        .map_or(0, |o| o.counters.get(CounterKind::Loyalty))
}

fn damage(engine: &Bench, object: ObjectId) -> u16 {
    engine.state().object(object).expect("still there").damage
}

fn gone(engine: &Bench, index: u32) -> bool {
    objects(engine, ZoneLocation::Battlefield, index).is_empty()
}

/// Each attacker its own player or planeswalker, and the enchantment is the
/// source: the lifelink creature gains nobody life.
#[test]
fn each_attacker_stings_what_it_attacks() {
    let mut engine = board(760, &[STING, RAIDER, SCOUT], &[WALKER]);
    let walker = on_board(&engine, WALKER);
    let pairs = vec![
        (on_board(&engine, RAIDER), Defender::Planeswalker(walker)),
        (on_board(&engine, SCOUT), Defender::Player(them())),
    ];
    attack(&mut engine, pairs);
    settle(&mut engine, me());
    assert_eq!(loyalty(&engine, walker), 4, "the raider's, once");
    assert_eq!(
        life(&engine, them()),
        18,
        "the scout's sting and its own ability"
    );
    assert_eq!(life(&engine, me()), 20, "no lifelink creature dealt it");
}

/// "It deals": the attacking creature is the source, and stays it after the
/// permanent whose ability this is has left.
#[test]
fn the_attacker_itself_deals_the_damage() {
    let mut engine = board(761, &[LANCE, RAIDER, TOOLS], &[]);
    let lance = on_board(&engine, LANCE);
    let pairs = vec![(on_board(&engine, RAIDER), Defender::Player(them()))];
    attack(&mut engine, pairs);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    use_on(&mut engine, TOOLS, DESTROY_ANY, &[lance]);
    settle(&mut engine, me());
    assert!(gone(&engine, LANCE));
    assert_eq!((life(&engine, me()), life(&engine, them())), (21, 19));
}

/// A planeswalker that is gone takes the damage with it: it never turns to
/// its controller.
#[test]
fn a_planeswalker_that_left_takes_no_damage_and_neither_does_its_controller() {
    let mut engine = board(762, &[STING, RAIDER, TOOLS], &[WALKER]);
    let walker = on_board(&engine, WALKER);
    let pairs = vec![(on_board(&engine, RAIDER), Defender::Planeswalker(walker))];
    attack(&mut engine, pairs);
    walk_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == me()),
    );
    use_on(&mut engine, TOOLS, DESTROY_ANY, &[walker]);
    settle(&mut engine, me());
    assert!(gone(&engine, WALKER));
    assert_eq!(life(&engine, them()), 20);
}

/// A battle is neither a player nor a planeswalker.
#[test]
fn an_attacked_battle_takes_nothing() {
    let mut engine = board(763, &[STING, RAIDER, SIEGE], &[]);
    let siege = on_board(&engine, SIEGE);
    let pairs = vec![(on_board(&engine, RAIDER), Defender::Battle(siege))];
    attack(&mut engine, pairs);
    settle(&mut engine, me());
    let defense = engine
        .state()
        .object(siege)
        .map_or(0, |o| o.counters.get(CounterKind::Defense));
    assert_eq!((defense, life(&engine, them())), (5, 20));
}

/// What is lethal counts the damage already marked, and one point from a
/// deathtouch source (CR 120.10).
#[test]
fn excess_damage_goes_to_the_controller_instead() {
    let mut engine = board(764, &[TOOLS], &[BEAR]);
    let bear = on_board(&engine, BEAR);
    use_on(&mut engine, TOOLS, OVERFLOW, &[bear]);
    settle(&mut engine, me());
    assert!(gone(&engine, BEAR));
    assert_eq!(life(&engine, them()), 19, "three to the bear, one over");

    let mut engine = board(765, &[TOOLS], &[BEAR]);
    let bear = on_board(&engine, BEAR);
    use_on(&mut engine, TOOLS, PRICK, &[bear]);
    settle(&mut engine, me());
    use_on(&mut engine, TOOLS, OVERFLOW, &[bear]);
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 18, "one was marked already");

    let mut engine = board(766, &[VENOM], &[TUSKER]);
    let tusker = on_board(&engine, TUSKER);
    use_on(&mut engine, VENOM, 0, &[tusker]);
    settle(&mut engine, me());
    assert!(gone(&engine, TUSKER));
    assert_eq!(life(&engine, them()), 17, "one is lethal from deathtouch");

    let mut engine = board(767, &[TOOLS], &[TUSKER]);
    let tusker = on_board(&engine, TUSKER);
    use_on(&mut engine, TOOLS, OVERFLOW, &[tusker]);
    settle(&mut engine, me());
    assert_eq!(
        (damage(&engine, tusker), life(&engine, them())),
        (4, 20),
        "nothing is left over"
    );
}

/// The target gone in response, the spell does nothing: nobody controls it.
#[test]
fn no_excess_without_the_creature() {
    let mut engine = board(768, &[TOOLS], &[BEAR]);
    let bear = on_board(&engine, BEAR);
    use_on(&mut engine, TOOLS, OVERFLOW, &[bear]);
    use_on(&mut engine, TOOLS, DESTROY_ANY, &[bear]);
    settle(&mut engine, me());
    assert_eq!(life(&engine, them()), 20);
}

/// "If the creature you control has trample": asked of the first target.
#[test]
fn a_bite_tramples_over_only_with_trample() {
    let mut engine = board(769, &[TOOLS, TUSKER], &[BEAR]);
    let pair = [on_board(&engine, TUSKER), on_board(&engine, BEAR)];
    use_on(&mut engine, TOOLS, GORE, &pair);
    settle(&mut engine, me());
    assert!(gone(&engine, BEAR));
    assert_eq!(life(&engine, them()), 18);

    let mut engine = board(770, &[TOOLS, BEAR], &[SCOUT]);
    let pair = [on_board(&engine, BEAR), on_board(&engine, SCOUT)];
    use_on(&mut engine, TOOLS, PRICK, &[pair[1]]);
    settle(&mut engine, me());
    use_on(&mut engine, TOOLS, GORE, &pair);
    settle(&mut engine, me());
    assert!(gone(&engine, SCOUT));
    assert_eq!(life(&engine, them()), 20, "no trample, nothing over");
}

/// "Equipped creature fights target creature": as it was attached last, and
/// not at all once the fighter is gone (CR 701.14b).
#[test]
fn the_attached_creature_fights() {
    let fight = |loses: Option<u32>| {
        let mut engine = board(771, &[HARNESS, TUSKER, TOOLS], &[BEAR]);
        let (harness, tusker) = (on_board(&engine, HARNESS), on_board(&engine, TUSKER));
        let bear = on_board(&engine, BEAR);
        engine.state.attach(harness, tusker);
        use_on(&mut engine, HARNESS, 0, &[bear]);
        if let Some(index) = loses {
            let lost = on_board(&engine, index);
            use_on(&mut engine, TOOLS, DESTROY_ANY, &[lost]);
        }
        settle(&mut engine, me());
        engine
    };
    let engine = fight(None);
    assert!(gone(&engine, BEAR));
    assert_eq!(damage(&engine, on_board(&engine, TUSKER)), 3);
    let engine = fight(Some(HARNESS));
    assert!(gone(&engine, BEAR), "the last known bearer still fights");
    let engine = fight(Some(TUSKER));
    assert_eq!(damage(&engine, on_board(&engine, BEAR)), 0, "no fight");
}

/// The last bearer is that creature and not what its card is by then: blinked
/// after the Equipment has gone, or before, it does not fight (CR 400.7).
#[test]
fn a_bearer_that_left_and_came_back_does_not_fight() {
    for harness_first in [true, false] {
        let mut engine = board(775, &[HARNESS, TUSKER, TOOLS], &[BEAR]);
        let (harness, tusker) = (on_board(&engine, HARNESS), on_board(&engine, TUSKER));
        let bear = on_board(&engine, BEAR);
        engine.state.attach(harness, tusker);
        use_on(&mut engine, HARNESS, 0, &[bear]);
        if harness_first {
            use_on(&mut engine, TOOLS, BLINK, &[tusker]);
            use_on(&mut engine, TOOLS, DESTROY_ANY, &[harness]);
        } else {
            use_on(&mut engine, TOOLS, DESTROY_ANY, &[harness]);
            use_on(&mut engine, TOOLS, BLINK, &[tusker]);
        }
        settle(&mut engine, me());
        assert!(gone(&engine, HARNESS));
        assert_eq!(damage(&engine, on_board(&engine, BEAR)), 0);
        assert_eq!(damage(&engine, on_board(&engine, TUSKER)), 0);
    }
}

/// "Whenever a creature you control enters, that creature fights …": the one
/// that entered, and none if it left first.
#[test]
fn the_entering_creature_fights() {
    for leaves in [false, true] {
        let mut engine = board(772, &[PIT, TOOLS], &[BEAR]);
        let bear = on_board(&engine, BEAR);
        let card = the(&engine, ZoneLocation::Hand(me()), TUSKER);
        engine
            .apply(me(), PlayerAction::CastSpell { card })
            .expect("a free creature");
        walk_until(&mut engine, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        aim(&mut engine, bear);
        if leaves {
            let tusker = on_board(&engine, TUSKER);
            use_on(&mut engine, TOOLS, DESTROY_ANY, &[tusker]);
        }
        settle(&mut engine, me());
        assert_eq!(gone(&engine, BEAR), !leaves);
        assert_eq!(gone(&engine, TUSKER), leaves);
    }
}

/// The planeswalker's loyalty is its counters as the ability resolves (CR
/// 306.5c), and one that is gone deals nothing.
#[test]
fn a_planeswalker_deals_damage_equal_to_its_loyalty() {
    let mut engine = board(773, &[TOOLS, WALKER], &[TUSKER]);
    let [walker, tusker] = [WALKER, TUSKER].map(|index| on_board(&engine, index));
    use_on(&mut engine, TOOLS, PRICK_WALKER, &[walker]);
    settle(&mut engine, me());
    use_on(&mut engine, TOOLS, LOYAL_BLOW, &[walker, tusker]);
    settle(&mut engine, me());
    assert_eq!((damage(&engine, tusker), loyalty(&engine, walker)), (4, 4));

    use_on(&mut engine, TOOLS, LOYAL_BLOW, &[walker, tusker]);
    use_on(&mut engine, TOOLS, DESTROY_ANY, &[walker]);
    settle(&mut engine, me());
    assert_eq!(damage(&engine, tusker), 4);
}

/// The second target deals the damage and the first takes it.
#[test]
fn the_second_target_bites_the_first() {
    let mut engine = board(774, &[TOOLS, BEAR], &[TUSKER]);
    let [bear, tusker] = [BEAR, TUSKER].map(|index| on_board(&engine, index));
    use_on(&mut engine, TOOLS, BITE_BACK, &[tusker, bear]);
    settle(&mut engine, me());
    assert_eq!((damage(&engine, tusker), damage(&engine, bear)), (3, 0));
}
