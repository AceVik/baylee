//! Haunt (CR 702.55) in the words the reader writes it.

use super::*;
use baylee_cards_dsl::prelude::{activated, cost, spell, static_ability, triggered};
use baylee_cards_dsl::{Filter, Modifier, TargetReq, TargetSpec, Trigger, TriggerZone, ZoneRef};

const GHOST: u32 = 9811;
const RITE: u32 = 9812;
const BEAR: u32 = 9813;
const KNIFE: u32 = 9814;
const NULL: u32 = 9815;
const LOOM: u32 = 9816;
const MIMIC: u32 = 9817;
const STONE: u32 = 9818;
const HAMMER: u32 = 9819;

static HAUNTED: Filter = Filter::HauntedBySource;
static RESOLVED: Filter = Filter::And(&[Filter::This, Filter::LastResolved]);
static ANY_CREATURE: Option<TargetReq> =
    Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)));
static AFTERWARDS: AbilityDef = triggered!(
    Trigger::Dies(&HAUNTED),
    &[Effect::gain_life(5)],
    zone = TriggerZone::Exile
);
static GHOST_AB: &[AbilityDef] = &[
    triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::ExileSourceHaunting],
        targets = ANY_CREATURE
    ),
    triggered!(Trigger::ETB, &[Effect::gain_life(5)]),
    AFTERWARDS,
];
static RITE_AB: &[AbilityDef] = &[
    spell!(&[Effect::gain_life(5)]),
    triggered!(
        Trigger::PutIntoGraveyard {
            origin: Some(ZoneRef::Stack),
            filter: &RESOLVED
        },
        &[Effect::ExileSourceHaunting],
        targets = ANY_CREATURE,
        zone = TriggerZone::Graveyard
    ),
    AFTERWARDS,
];
static KNIFE_AB: &[AbilityDef] = &[activated!(
    cost!("{0}"),
    &[Effect::destroy(TargetSpec::Object(&Filter::CREATURE))],
    targets = ANY_CREATURE
)];
static LOOM_AB: &[AbilityDef] = &[activated!(
    cost!("{0}"),
    &[Effect::bounce(TargetSpec::Object(&Filter::CREATURE))],
    targets = ANY_CREATURE
)];
/// Duplicant without its own question: a shape taken from a creature card
/// exiled with it.
static MIMIC_AB: &[AbilityDef] = &[static_ability!(
    Filter::This,
    Modifier::CopyLastExiledCreaturePTAndSubtypes
)];
static STONE_AB: &[AbilityDef] = &[static_ability!(
    Filter::Named("Bear"),
    Modifier::BecomeOnly {
        types: TypeSet::ARTIFACT,
        subtypes: &[],
    }
)];
static HAMMER_AB: &[AbilityDef] = &[activated!(
    cost!("{0}"),
    &[Effect::destroy(TargetSpec::Object(&Filter::Any))],
    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::Any)))
)];
static NULL_AB: &[AbilityDef] = &[spell!(
    &[Effect::CounterTargetSpell],
    targets = Some(TargetReq::one(TargetSpec::Spell(&Filter::Any)))
)];

fn board(mine: &[u32], hand: &[u32]) -> Bench {
    let plain = |index, name, types, abilities| {
        card(
            index,
            face(name, "{0}", types),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        card(
            GHOST,
            creature_face("Ghost", "{0}", 1, 1),
            KeywordSet::EMPTY,
            GHOST_AB,
        ),
        card(
            BEAR,
            creature_face("Bear", "{0}", 2, 2),
            KeywordSet::EMPTY,
            &[],
        ),
        plain(RITE, "Rite", TypeSet::INSTANT, RITE_AB),
        plain(NULL, "Null", TypeSet::INSTANT, NULL_AB),
        plain(KNIFE, "Knife", TypeSet::ARTIFACT, KNIFE_AB),
        plain(LOOM, "Loom", TypeSet::ARTIFACT, LOOM_AB),
        plain(STONE, "Stone", TypeSet::ARTIFACT, STONE_AB),
        plain(HAMMER, "Hammer", TypeSet::ARTIFACT, HAMMER_AB),
        card(
            MIMIC,
            creature_face("Mimic", "{0}", 2, 4),
            KeywordSet::EMPTY,
            MIMIC_AB,
        ),
    ];
    let mut engine = bench(
        9_811,
        cards,
        [Seat::with(mine).holding(hand), Seat::default()],
    );
    to_main(&mut engine, me());
    engine
}

fn aim(engine: &mut Bench, at: ObjectId) {
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![at],
                players: vec![],
            },
        )
        .expect("a legal target");
}

fn on(engine: &mut Bench, tool: u32, at: ObjectId) {
    let tool = the(engine, ZoneLocation::Battlefield, tool);
    activate(engine, me(), tool, 0);
    aim(engine, at);
}

/// Passes until a target is asked for, or nothing is left to resolve.
fn until_asked(engine: &mut Bench) -> bool {
    for _ in 0..12 {
        match engine.pending().clone() {
            Pending::ChooseTargets { .. } => return true,
            Pending::Priority { player, .. } if !engine.state().zones.stack_is_empty() => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            _ => return false,
        }
    }
    false
}

fn zone(engine: &Bench, id: ObjectId) -> Zone {
    engine.state().object(id).unwrap().zone
}

/// It dies, is exiled haunting the bear, and speaks once more when the bear
/// dies: once, though the bear comes back and dies again.
#[test]
fn a_creature_haunts_and_answers_once() {
    let mut engine = board(&[GHOST, BEAR, KNIFE], &[]);
    let start = life(&engine, me());
    let [ghost, bear] = [GHOST, BEAR].map(|i| the(&engine, ZoneLocation::Battlefield, i));
    on(&mut engine, KNIFE, ghost);
    assert!(until_asked(&mut engine), "whom it haunts");
    aim(&mut engine, bear);
    settle(&mut engine, me());
    assert_eq!(zone(&engine, ghost), Zone::Exile);
    assert_eq!(
        crate::eval::public_linked_exile_cards(engine.state(), bear),
        [ghost],
        "the table sees whom it haunts"
    );
    assert_eq!(life(&engine, me()), start);
    on(&mut engine, KNIFE, bear);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), start + 5);
    assert_eq!(zone(&engine, ghost), Zone::Exile);
}

/// The haunted creature is one object: returned to a hand and cast again, it
/// is haunted no longer (CR 400.7).
#[test]
fn a_creature_that_left_is_haunted_no_longer() {
    let mut engine = board(&[GHOST, BEAR, KNIFE, LOOM], &[]);
    let start = life(&engine, me());
    let [ghost, bear] = [GHOST, BEAR].map(|i| the(&engine, ZoneLocation::Battlefield, i));
    on(&mut engine, KNIFE, ghost);
    assert!(until_asked(&mut engine));
    aim(&mut engine, bear);
    settle(&mut engine, me());
    on(&mut engine, LOOM, bear);
    settle(&mut engine, me());
    engine
        .apply(me(), PlayerAction::CastSpell { card: bear })
        .expect("free");
    settle(&mut engine, me());
    let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
    on(&mut engine, KNIFE, bear);
    settle(&mut engine, me());
    assert_eq!(life(&engine, me()), start);
}

/// "The creature it haunts" is the object haunt targeted, whether or not it is
/// still a creature (CR 702.55b).
#[test]
fn it_answers_for_a_creature_that_is_none_any_more() {
    let mut engine = board(&[GHOST, BEAR, KNIFE, HAMMER], &[STONE]);
    let start = life(&engine, me());
    let [ghost, bear] = [GHOST, BEAR].map(|i| the(&engine, ZoneLocation::Battlefield, i));
    on(&mut engine, KNIFE, ghost);
    assert!(until_asked(&mut engine));
    aim(&mut engine, bear);
    settle(&mut engine, me());
    let stone = the(&engine, ZoneLocation::Hand(me()), STONE);
    engine
        .apply(me(), PlayerAction::CastSpell { card: stone })
        .expect("free");
    settle(&mut engine, me());
    let types = engine.state().object(bear).unwrap().characteristics().types;
    assert!(!types.contains(TypeSet::CREATURE));
    on(&mut engine, HAMMER, bear);
    settle(&mut engine, me());
    assert_eq!(zone(&engine, bear), Zone::Graveyard);
    assert_eq!(life(&engine, me()), start + 5);
}

/// A card that haunts a creature was not exiled with it (CR 406.6): Duplicant
/// takes no shape from its ghost. The table still sees the link.
#[test]
fn a_haunting_card_is_not_exiled_with_the_creature() {
    let mut engine = board(&[GHOST, MIMIC, KNIFE], &[]);
    let [ghost, mimic] = [GHOST, MIMIC].map(|i| the(&engine, ZoneLocation::Battlefield, i));
    on(&mut engine, KNIFE, ghost);
    assert!(until_asked(&mut engine));
    aim(&mut engine, mimic);
    settle(&mut engine, me());
    assert_eq!(zone(&engine, ghost), Zone::Exile);
    let shape = engine.state().object(mimic).unwrap().characteristics();
    assert_eq!((shape.power, shape.toughness), (Some(2), Some(4)));
    assert_eq!(
        crate::eval::public_linked_exile_cards(engine.state(), mimic),
        [ghost]
    );
}

/// A spell that resolves haunts; one that is countered does not.
#[test]
fn a_spell_haunts_only_when_it_resolves() {
    for countered in [false, true] {
        let mut engine = board(&[BEAR, KNIFE], &[RITE, NULL]);
        let start = life(&engine, me());
        let [rite, null] = [RITE, NULL].map(|i| the(&engine, ZoneLocation::Hand(me()), i));
        let bear = the(&engine, ZoneLocation::Battlefield, BEAR);
        engine
            .apply(me(), PlayerAction::CastSpell { card: rite })
            .unwrap();
        if countered {
            engine
                .apply(me(), PlayerAction::CastSpell { card: null })
                .unwrap();
            aim(&mut engine, rite);
        }
        assert_eq!(until_asked(&mut engine), !countered);
        if countered {
            assert_eq!(zone(&engine, rite), Zone::Graveyard);
            assert_eq!(life(&engine, me()), start);
            continue;
        }
        aim(&mut engine, bear);
        settle(&mut engine, me());
        assert_eq!(zone(&engine, rite), Zone::Exile);
        on(&mut engine, KNIFE, bear);
        settle(&mut engine, me());
        assert_eq!(life(&engine, me()), start + 10);
    }
}
