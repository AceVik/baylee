//! "You may pay {0} rather than pay the equip cost of the first equip ability
//! you activate each turn" (`StaticRule::AlternativeActivationCost`,
//! CR 118.9), played by permanents nobody printed. No board here has a land:
//! what is offered is offered for the other cost.

use super::*;
use crate::choice::YesNoPrompt;
use crate::object::CounterKind;
use baylee_cards_dsl::prelude::{activated, cost, crew, equip, static_ability};
use baylee_cards_dsl::{
    ActivatedAbilityKind, CostPart, CostReduction, Filter, Modifier, StaticRule, TargetReq,
};
use baylee_core::generated::subtypes;

const FORGE: u32 = 9741;
const BLADE: u32 = 9742;
const HOOK: u32 = 9743;
const BEAR: u32 = 9744;
const IDLE_BLADE: u32 = 9745;
const SPIRIT: u32 = 9746;
const HERO: u32 = 9747;
const DRIFT: u32 = 9748;
const CYCLER: u32 = 9749;
const HEART: u32 = 9750;
const WALKER: u32 = 9751;

static YOUR_WALKER: Filter = Filter::And(&[Filter::PLANESWALKER, Filter::ControlledByYou]);

static FORGE_AB: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::Rule(StaticRule::AlternativeActivationCost {
        kind: ActivatedAbilityKind::Equip,
        cost: &Cost::FREE,
        first_each_turn: true,
    })
)];
/// Equip {3}, and beside it the same attachment at instant speed, which is no
/// equip ability.
static BLADE_AB: &[AbilityDef] = &[
    equip!("{3}"),
    paid(
        cost!("{3}"),
        &[Effect::AttachSelf {
            target: baylee_cards_dsl::EQUIP_TARGET,
        }],
        Some(TargetReq::one(baylee_cards_dsl::EQUIP_TARGET)),
    ),
];
static IDLE_BLADE_AB: &[AbilityDef] = &[equip!("{0}")];
static HOOK_AB: &[AbilityDef] = &[equip!(Cost {
    mana: ManaCost::ZERO,
    parts: &[CostPart::Sacrifice(&Filter::YOUR_CREATURE)],
})];
static SPIRIT_AB: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::Rule(StaticRule::AlternativeActivationCost {
        kind: ActivatedAbilityKind::PowerUp,
        cost: &Cost::FREE,
        first_each_turn: true,
    })
)];
static HERO_AB: &[AbilityDef] = &[activated!(
    cost!("{X}{4}"),
    &[Effect::gain_life(1)],
    once_per_permanent = true,
    cost_reduction = Some(CostReduction::OwnManaCostIfEnteredThisTurn)
)];
static DRIFT_AB: &[AbilityDef] = &[static_ability!(
    Filter::Any,
    Modifier::Rule(StaticRule::AlternativeActivationCost {
        kind: ActivatedAbilityKind::Cycling,
        cost: &Cost {
            mana: ManaCost::ZERO,
            parts: &[CostPart::DiscardSelf],
        },
        first_each_turn: false,
    })
)];
static CYCLER_AB: &[AbilityDef] = &[activated!(
    cost!("{5}", DiscardSelf),
    &[Effect::draw(1)],
    zone = ActivationZone::Hand
)];
static HEART_AB: &[AbilityDef] = &[
    crew!(3),
    static_ability!(
        Filter::This,
        Modifier::Rule(StaticRule::AlternativeActivationCost {
            kind: ActivatedAbilityKind::Crew,
            cost: &Cost {
                mana: ManaCost::ZERO,
                parts: &[CostPart::RemoveAnyCounter {
                    count: 1,
                    kind: Some(baylee_cards_dsl::CounterKind::Loyalty),
                    filter: &YOUR_WALKER,
                }],
            },
            first_each_turn: false,
        })
    ),
];

fn cards() -> Vec<&'static CardDef> {
    let made = |index, name, types, subtypes, abilities| {
        let face = FaceDef {
            types,
            subtypes,
            ..creature_face(name, "{1}", 3, 3)
        };
        card(index, face, KeywordSet::EMPTY, abilities)
    };
    let equipment: &'static [_] = &[subtypes::artifact::EQUIPMENT];
    let walker = FaceDef {
        loyalty: Some(3),
        ..face("Walker", "{3}", TypeSet::PLANESWALKER)
    };
    vec![
        made(FORGE, "Forge", TypeSet::ENCHANTMENT, &[], FORGE_AB),
        made(BLADE, "Blade", TypeSet::ARTIFACT, equipment, BLADE_AB),
        made(HOOK, "Hook", TypeSet::ARTIFACT, equipment, HOOK_AB),
        made(
            IDLE_BLADE,
            "Idle Blade",
            TypeSet::ARTIFACT,
            equipment,
            IDLE_BLADE_AB,
        ),
        made(BEAR, "Bear", TypeSet::CREATURE, &[], &[]),
        made(SPIRIT, "Spirit", TypeSet::ENCHANTMENT, &[], SPIRIT_AB),
        made(HERO, "Hero", TypeSet::CREATURE, &[], HERO_AB),
        made(DRIFT, "Drift", TypeSet::ENCHANTMENT, &[], DRIFT_AB),
        made(CYCLER, "Cycler", TypeSet::CREATURE, &[], CYCLER_AB),
        made(
            HEART,
            "Heart",
            TypeSet::ARTIFACT,
            &[subtypes::artifact::VEHICLE],
            HEART_AB,
        ),
        card(WALKER, walker, KeywordSet::EMPTY, &[]),
    ]
}

fn mine(engine: &Bench, index: u32) -> ObjectId {
    *objects(engine, ZoneLocation::Battlefield, index)
        .iter()
        .find(|id| engine.state().object(**id).unwrap().controller == me())
        .expect("on my side")
}

fn offered(engine: &Bench, index: u32, ability: u32) -> bool {
    offer(engine)
        .1
        .abilities
        .contains(&(mine(engine, index), ability))
}

fn equip(engine: &mut Bench, index: u32, whom: ObjectId) {
    activate(engine, me(), mine(engine, index), 0);
    engine
        .apply(
            me(),
            PlayerAction::ChooseTargets {
                objects: vec![whom],
                players: vec![],
            },
        )
        .expect("a creature you control");
}

fn attached(engine: &Bench, index: u32) -> Option<ObjectId> {
    engine
        .state()
        .object(mine(engine, index))
        .unwrap()
        .attached_to
}

/// One activation each turn and only of equip; whatever equip came first is the
/// first, the one that cost nothing anyway included.
#[test]
fn the_first_equip_of_a_turn_costs_nothing() {
    let mut engine = bench(
        1,
        cards(),
        [
            Seat::with(&[FORGE, BLADE, IDLE_BLADE, BEAR]),
            Seat::with(&[BLADE, BEAR]),
        ],
    );
    to_main(&mut engine, me());
    assert!(offered(&engine, BLADE, 0));
    assert!(!offered(&engine, BLADE, 1), "no equip ability");
    let bear = mine(&engine, BEAR);
    equip(&mut engine, BLADE, bear);
    settle(&mut engine, me());
    assert_eq!(attached(&engine, BLADE), Some(bear));
    assert!(!offered(&engine, BLADE, 0), "the second costs {{3}}");

    to_main(&mut engine, them());
    let (_, legal) = offer(&engine);
    let theirs = |id: &ObjectId| engine.state().object(*id).unwrap().controller == them();
    assert!(!legal.abilities.iter().any(|(id, _)| theirs(id)));

    to_main(&mut engine, me());
    assert!(offered(&engine, BLADE, 0), "a new turn has a first again");
    equip(&mut engine, IDLE_BLADE, bear);
    settle(&mut engine, me());
    assert!(!offered(&engine, BLADE, 0));
}

/// A game without a card that asks keeps no record, so no hash of it moves.
#[test]
fn nothing_is_written_down_where_nobody_asks() {
    for (forge, records) in [(BEAR, 0), (FORGE, 1)] {
        let mut engine = bench(
            2,
            cards(),
            [Seat::with(&[forge, IDLE_BLADE, HERO]), Seat::default()],
        );
        to_main(&mut engine, me());
        let hero = mine(&engine, HERO);
        equip(&mut engine, IDLE_BLADE, hero);
        settle(&mut engine, me());
        let record = &engine.state().per_turn.keyword_activations;
        assert_eq!(record.items.len(), records);
    }
}

/// "You may": a cost of another kind than mana can be worth paying, so both are
/// put to the player (CR 118.9).
#[test]
fn a_sacrifice_is_still_there_to_be_chosen() {
    for free in [true, false] {
        let mut engine = bench(
            3,
            cards(),
            [Seat::with(&[FORGE, HOOK, BEAR, HERO]), Seat::default()],
        );
        to_main(&mut engine, me());
        let (bear, hero) = (mine(&engine, BEAR), mine(&engine, HERO));
        let hook = mine(&engine, HOOK);
        activate(&mut engine, me(), hook, 0);
        assert!(
            matches!(
                engine.pending(),
                Pending::YesNo {
                    prompt: YesNoPrompt::ChooseFirstCostBranch { index: 0 },
                    ..
                }
            ),
            "{:?}",
            engine.pending()
        );
        engine
            .apply(me(), PlayerAction::YesNo(free))
            .expect("either is payable");
        let mut paid_with = Vec::new();
        for _ in 0..2 {
            let answer = match engine.pending() {
                Pending::ChooseTargets { .. } => PlayerAction::ChooseTargets {
                    objects: vec![hero],
                    players: vec![],
                },
                Pending::ChooseCards { options, .. } => {
                    paid_with.clone_from(options);
                    PlayerAction::ChooseObjects {
                        objects: vec![bear],
                    }
                }
                _ => break,
            };
            engine.apply(me(), answer).expect("a legal answer");
        }
        assert_eq!(paid_with.contains(&bear), !free);
        settle(&mut engine, me());
        assert_eq!(attached(&engine, HOOK), Some(hero));
        assert_eq!(
            objects(&engine, ZoneLocation::Battlefield, BEAR).len(),
            usize::from(free)
        );
    }
}

/// The other cost has no X in it, so nobody is asked for one (CR 107.3b).
#[test]
fn a_power_up_paid_with_nothing_asks_for_no_x() {
    for (helper, may) in [(SPIRIT, true), (FORGE, false)] {
        let mut engine = bench(4, cards(), [Seat::with(&[helper, HERO]), Seat::default()]);
        to_main(&mut engine, me());
        assert_eq!(offered(&engine, HERO, 0), may);
        if may {
            let before = life(&engine, me());
            let hero = mine(&engine, HERO);
            activate(&mut engine, me(), hero, 0);
            settle(&mut engine, me());
            assert_eq!(life(&engine, me()), before + 1);
        }
    }
}

/// {0} stands in for the cycling cost; the discard is the keyword's own part
/// (CR 702.29a).
#[test]
fn a_card_cycled_for_nothing_is_discarded_all_the_same() {
    let mut engine = bench(
        5,
        cards(),
        [Seat::with(&[DRIFT]).holding(&[CYCLER]), Seat::default()],
    );
    to_main(&mut engine, me());
    let hand = |engine: &Bench| engine.state().zones.list(ZoneLocation::Hand(me())).len();
    let (card, before) = (
        the(&engine, ZoneLocation::Hand(me()), CYCLER),
        hand(&engine),
    );
    activate(&mut engine, me(), card, 0);
    settle(&mut engine, me());
    the(&engine, ZoneLocation::Graveyard(me()), CYCLER);
    assert_eq!(hand(&engine), before, "one discarded, one drawn");
}

/// A rule about one permanent's own cost: a loyalty counter crews it where no
/// creature can.
#[test]
fn a_loyalty_counter_crews_the_vehicle_that_says_so() {
    let mut engine = bench(
        6,
        cards(),
        [Seat::with(&[HEART, WALKER]), Seat::with(&[WALKER])],
    );
    to_main(&mut engine, me());
    let (heart, walker) = (mine(&engine, HEART), mine(&engine, WALKER));
    let loyalty = |engine: &Bench| {
        engine
            .state()
            .object(walker)
            .unwrap()
            .counters
            .get(CounterKind::Loyalty)
    };
    let before = loyalty(&engine);
    activate(&mut engine, me(), heart, 0);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("which one gives the counter: {:?}", engine.pending());
    };
    assert_eq!(options, [walker], "only a planeswalker I control");
    engine
        .apply(me(), PlayerAction::ChooseObjects { objects: options })
        .expect("it has a counter");
    settle(&mut engine, me());
    assert_eq!(loyalty(&engine), before - 1);
    let types = engine
        .state()
        .object(heart)
        .unwrap()
        .characteristics()
        .types;
    assert!(types.contains(TypeSet::CREATURE));
}
