//! "… is a colorless land with '{T}: Add {C}' and loses all other card types
//! and abilities" (`Modifier::BecomeOnly`, `Modifier::LoseAllOtherAbilities`,
//! CR 205.1a, 613.7) and "loses all land types" (`Modifier::LoseLandTypes`).

use super::*;
use baylee_cards_dsl::prelude::{activated, cost, static_ability};
use baylee_cards_dsl::{Color, ColorSet, Filter, Modifier};
use baylee_core::generated::subtypes;
use baylee_core::mana::ManaColor;
use baylee_core::types::SubtypeSet;

const LORD: u32 = 9871;
const MOON: u32 = 9872;
const GOLEM: u32 = 9873;
const PLAINS: u32 = 9874;
const LATE_LORD: u32 = 9875;
const MUTATION: u32 = 9876;
const BLIGHT: u32 = 9877;

static ADD_C: &[Effect] = &[Effect::mana(ManaColor::Colorless, 1)];
static VICTIMS: Filter = Filter::Or(&[Filter::Named("Golem"), Filter::Named("Plains")]);
static LORD_AB: &[AbilityDef] = &[static_ability!(
    Filter::Named("Golem"),
    Modifier::AddKeyword(KeywordSet::FLYING)
)];
static LATE_LORD_AB: &[AbilityDef] = &[static_ability!(
    Filter::Named("Golem"),
    Modifier::AddKeyword(KeywordSet::VIGILANCE)
)];
static MOON_AB: &[AbilityDef] = &[
    static_ability!(
        VICTIMS,
        Modifier::BecomeOnly {
            types: TypeSet::LAND,
            subtypes: &[],
        }
    ),
    static_ability!(VICTIMS, Modifier::SetColor(ColorSet::EMPTY)),
    static_ability!(VICTIMS, Modifier::LoseAllOtherAbilities),
    static_ability!(
        VICTIMS,
        Modifier::GrantActivated {
            cost: baylee_cards_dsl::Cost::TAP,
            effects: ADD_C,
            mana_ability: true,
        }
    ),
];
static MUTATION_AB: &[AbilityDef] = &[static_ability!(
    Filter::Named("Golem"),
    Modifier::BecomeOnly {
        types: TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes: &[subtypes::creature::INSECT],
    }
)];
static BLIGHT_AB: &[AbilityDef] = &[static_ability!(Filter::LAND, Modifier::LoseLandTypes)];
static GOLEM_AB: &[AbilityDef] = &[activated!(cost!("{0}"), &[Effect::gain_life(1)])];

fn board(mine: &[u32], hand: &[u32]) -> Bench {
    let artifact = |index, name, abilities| {
        card(
            index,
            face(name, "{0}", TypeSet::ARTIFACT),
            KeywordSet::EMPTY,
            abilities,
        )
    };
    let cards = vec![
        artifact(LORD, "Lord", LORD_AB),
        artifact(LATE_LORD, "Late Lord", LATE_LORD_AB),
        artifact(MOON, "Moon", MOON_AB),
        artifact(MUTATION, "Mutation", MUTATION_AB),
        artifact(BLIGHT, "Blight", BLIGHT_AB),
        card(
            GOLEM,
            FaceDef {
                types: TypeSet::ARTIFACT.union(TypeSet::CREATURE),
                subtypes: &[
                    subtypes::artifact::EQUIPMENT,
                    subtypes::creature::GOLEM,
                    subtypes::enchantment::SHRINE,
                ],
                color_indicator: ColorSet::of(Color::Red),
                ..creature_face("Golem", "{3}", 3, 3)
            },
            KeywordSet::TRAMPLE,
            GOLEM_AB,
        ),
        card(
            PLAINS,
            FaceDef {
                subtypes: &[subtypes::land::PLAINS],
                ..face("Plains", "", TypeSet::LAND)
            },
            KeywordSet::EMPTY,
            &[],
        ),
    ];
    let mut engine = bench(
        9_871,
        cards,
        [Seat::with(mine).holding(hand), Seat::default()],
    );
    to_main(&mut engine, me());
    engine
}

fn look(engine: &Bench, index: u32) -> (TypeSet, SubtypeSet, ColorSet, KeywordSet) {
    let id = the(engine, ZoneLocation::Battlefield, index);
    let c = engine
        .state()
        .object(id)
        .expect("in play")
        .characteristics();
    (c.types, c.subtypes, c.colors, c.keywords)
}

/// What the sentence gives stands beside what it takes: printed abilities and
/// earlier grants are gone, the granted mana ability works, and a grant that
/// comes later works too.
#[test]
fn one_ability_is_left_and_later_ones_come_on_top() {
    let mut engine = board(&[LORD, GOLEM, PLAINS, MOON], &[LATE_LORD]);
    assert_eq!(
        look(&engine, GOLEM),
        (
            TypeSet::LAND,
            SubtypeSet::default(),
            ColorSet::EMPTY,
            KeywordSet::EMPTY
        )
    );
    let golem = the(&engine, ZoneLocation::Battlefield, GOLEM);
    let plains = the(&engine, ZoneLocation::Battlefield, PLAINS);
    let (_, legal) = offer(&engine);
    assert!(!legal.abilities.contains(&(golem, 0)), "its own is gone");
    for source in [golem, plains] {
        let index = legal
            .abilities
            .iter()
            .find(|(id, _)| *id == source)
            .map(|(_, index)| *index);
        let action = match index {
            Some(ability_index) => PlayerAction::ActivateAbility {
                source,
                ability_index,
            },
            None => PlayerAction::ActivateManaAbility { source },
        };
        engine.apply(me(), action).expect("the one ability left");
    }
    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(pool.available(ManaColor::Colorless), 2);
    assert_eq!(pool.available(ManaColor::White), 0, "a Plains only by name");
    let late = the(&engine, ZoneLocation::Hand(me()), LATE_LORD);
    engine
        .apply(me(), PlayerAction::CastSpell { card: late })
        .expect("free");
    settle(&mut engine, me());
    assert_eq!(look(&engine, GOLEM).3, KeywordSet::VIGILANCE);
}

/// A subtype goes with its card type, stays with one the object keeps, and
/// gives way to a named one of its own set.
#[test]
fn subtypes_follow_the_card_types_that_are_left() {
    let engine = board(&[GOLEM, PLAINS, MOON], &[]);
    assert_eq!(
        look(&engine, PLAINS).1,
        SubtypeSet::from_slice(&[subtypes::land::PLAINS])
    );
    let engine = board(&[GOLEM, MUTATION], &[]);
    let (types, subtypes_now, colors, keywords) = look(&engine, GOLEM);
    assert_eq!(types, TypeSet::ARTIFACT.union(TypeSet::CREATURE));
    assert_eq!(
        subtypes_now,
        SubtypeSet::from_slice(&[subtypes::artifact::EQUIPMENT, subtypes::creature::INSECT])
    );
    assert_eq!(colors, ColorSet::of(Color::Red));
    assert_eq!(keywords, KeywordSet::TRAMPLE, "types alone take no ability");
}

/// Without its land type a basic land makes nothing (CR 305.6).
#[test]
fn a_land_without_land_types_has_no_mana_of_its_own() {
    let engine = board(&[PLAINS, BLIGHT], &[]);
    assert!(look(&engine, PLAINS).1.is_empty());
    let plains = the(&engine, ZoneLocation::Battlefield, PLAINS);
    let (_, legal) = offer(&engine);
    assert!(!legal.mana_abilities.contains(&plains));
}
