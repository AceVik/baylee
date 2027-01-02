//! `Filter::WithAbility`, `Filter::PowerAgainstToughness` and
//! `Filter::PowerPlusToughnessAtMost` on cards in hand, on creatures, and on
//! what lost its abilities.

use super::*;
use baylee_cards_dsl::{
    ActivationZone, Amount, AmountCmp, FaceRare, Filter, Find, ManaCost, Modifier, NamedAbility,
    TargetSpec, Trigger, activated, cost, static_ability, triggered,
};

const CYCLER: u32 = 9773;
const LANDCYCLER: u32 = 9774;
const RECALL: u32 = 9775;
const CASCADER: u32 = 9776;
const CONVOKER: u32 = 9777;
const MUTATOR: u32 = 9778;
const WALL: u32 = 9779;
/// "Creatures have cascade" in short: gives every spell cascade.
const STORMGIVER: u32 = 9786;

static CYCLES: &[AbilityDef] = &[activated!(
    cost!("{2}", DiscardSelf),
    &[Effect::draw(1)],
    zone = ActivationZone::Hand
)];
static FINDS_A_LAND: &[AbilityDef] = &[activated!(
    cost!("{2}", DiscardSelf),
    &[Effect::SearchLibrary {
        filter: &Filter::HasType(TypeSet::LAND),
        finds: &[Find::HAND],
        optional: false,
    }],
    zone = ActivationZone::Hand
)];
static CASCADES: &[AbilityDef] = &[triggered!(
    Trigger::SpellCast(&Filter::This),
    &[Effect::Cascade]
)];
static GIVES_CASCADE: &[AbilityDef] = &[static_ability!(
    Filter::HasType(TypeSet::CREATURE),
    Modifier::GrantCascade(1)
)];

fn board(field: &[u32], hand: &[u32]) -> Bench {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut recall = face("Recall", "{1}", TypeSet::SORCERY);
    recall.rare = rare(FaceRare {
        flashback: Some(ManaCost::parse("{3}")),
        ..FaceRare::NONE
    });
    let mut convoker = creature_face("Convoker", "{3}", 2, 2);
    convoker.convoke = true;
    let mut mutator = creature_face("Mutator", "{3}", 2, 3);
    mutator.rare = rare(FaceRare {
        mutate: Some(ManaCost::parse("{2}")),
        ..FaceRare::NONE
    });
    let mut engine = bench_now(
        3_529,
        vec![
            of(CYCLER, creature_face("Cycler", "{3}", 3, 2), CYCLES),
            of(
                LANDCYCLER,
                creature_face("Landcycler", "{3}", 1, 1),
                FINDS_A_LAND,
            ),
            of(RECALL, recall, &[]),
            of(CASCADER, creature_face("Cascader", "{5}", 4, 4), CASCADES),
            of(CONVOKER, convoker, &[]),
            of(MUTATOR, mutator, &[]),
            of(WALL, creature_face("Wall", "{1}", 0, 6), &[]),
            of(
                STORMGIVER,
                face("Stormgiver", "{4}", TypeSet::ENCHANTMENT),
                GIVES_CASCADE,
            ),
        ],
        [Seat::with(field).holding(hand), Seat::default()],
    );
    to_main(&mut engine, me());
    engine
}

const ALL: [u32; 7] = [
    CYCLER, LANDCYCLER, RECALL, CASCADER, CONVOKER, MUTATOR, WALL,
];

fn that_match(engine: &Bench, zone: ZoneLocation, filter: &Filter) -> Vec<u32> {
    let mut found: Vec<u32> = ALL
        .into_iter()
        .filter(|&index| {
            let id = the(engine, zone, index);
            let object = engine.state().object(id).expect("there");
            crate::eval::matches(filter, engine.state(), object, me(), id)
        })
        .collect();
    found.sort_unstable();
    found
}

#[test]
fn a_card_in_hand_has_the_ability_its_keyword_names() {
    let engine = board(&[], &ALL);
    let hand = ZoneLocation::Hand(me());
    for (named, which) in [
        (NamedAbility::Cycling, vec![CYCLER, LANDCYCLER]),
        (NamedAbility::Flashback, vec![RECALL]),
        (NamedAbility::Cascade, vec![CASCADER]),
        (NamedAbility::Convoke, vec![CONVOKER]),
        (NamedAbility::Mutate, vec![MUTATOR]),
        (NamedAbility::Disturb, vec![]),
    ] {
        assert_eq!(
            that_match(&engine, hand, &Filter::WithAbility(named)),
            which,
            "{named:?}"
        );
    }
}

#[test]
fn an_ability_counts_when_something_else_gives_it() {
    let field: Vec<u32> = ALL
        .into_iter()
        .filter(|&index| index != RECALL)
        .chain([STORMGIVER])
        .collect();
    let engine = board(&field, &[]);
    let id = the(&engine, ZoneLocation::Battlefield, WALL);
    let wall = engine.state().object(id).expect("there");
    assert!(crate::eval::matches(
        &Filter::WithAbility(NamedAbility::Cascade),
        engine.state(),
        wall,
        me(),
        id
    ));
}

#[test]
fn a_creature_is_measured_against_itself() {
    let engine = board(&[], &ALL);
    let hand = ZoneLocation::Hand(me());
    for (filter, which) in [
        (
            Filter::PowerAgainstToughness(AmountCmp::LessThan),
            vec![MUTATOR, WALL],
        ),
        (
            Filter::PowerAgainstToughness(AmountCmp::Equal),
            vec![LANDCYCLER, CASCADER, CONVOKER],
        ),
        (
            Filter::PowerPlusToughnessAtMost(5),
            vec![CYCLER, LANDCYCLER, CONVOKER, MUTATOR],
        ),
    ] {
        assert_eq!(that_match(&engine, hand, &filter), which, "{filter:?}");
    }
}

/// "Whenever another creature you control enters, return up to one target
/// creature with lesser mana value to its owner's hand."
const WORRIER: u32 = 9787;
const MIDDLING: u32 = 9788;

static LESSER: Filter = Filter::And(&[
    Filter::HasType(TypeSet::CREATURE),
    Filter::CmcAtMostAmount(&Amount::EventManaValue),
    Filter::Not(&Filter::CmcEqualsAmount(&Amount::EventManaValue)),
]);
static WORRIES: &[AbilityDef] = &[triggered!(
    Trigger::EntersBattlefield(&Filter::And(&[
        Filter::HasType(TypeSet::CREATURE),
        Filter::Another
    ])),
    &[Effect::destroy(TargetSpec::Object(&LESSER))],
    targets = Some(TargetReq::up_to(TargetSpec::Object(&LESSER), 1))
)];

/// Two for {1}, one for {5} and one for {3} are there as another for {3}
/// enters: what its trigger may aim at.
fn offered_for_a_three(revision: u16) -> (Vec<ObjectId>, Vec<ObjectId>) {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let mut engine = bench_at(
        revision,
        3_530,
        vec![
            of(WORRIER, creature_face("Worrier", "{5}", 3, 3), WORRIES),
            of(WALL, creature_face("Wall", "{1}", 0, 6), &[]),
            of(MIDDLING, creature_face("Middling", "{3}", 2, 2), &[]),
        ],
        [
            Seat::with(&[WORRIER, MIDDLING]).holding(&[MIDDLING]),
            Seat::with(&[WALL, WALL]),
        ],
    );
    to_main(&mut engine, me());
    let mut walls = objects(&engine, ZoneLocation::Battlefield, WALL);
    walls.sort_unstable();
    add_pool(
        &mut engine,
        me(),
        baylee_core::mana::ManaColor::Colorless,
        3,
    );
    let card = the(&engine, ZoneLocation::Hand(me()), MIDDLING);
    engine
        .apply(me(), PlayerAction::CastSpell { card })
        .expect("castable");
    walk_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. }) || e.state().zones.stack_is_empty()
    });
    let mut options = match engine.pending() {
        Pending::ChooseTargets { options, .. } => options.clone(),
        _ => Vec::new(),
    };
    options.sort_unstable();
    (options, walls)
}

/// A death froze the mana value a target is measured by; what enters is there
/// to be asked (CR 603.3d).
#[test]
fn a_target_is_measured_by_what_entered() {
    let (offered, walls) = offered_for_a_three(baylee_core::preset::RULES_REVISION);
    assert_eq!(offered, walls);
    let (offered, _) = offered_for_a_three(9);
    assert_eq!(offered, []);
}
