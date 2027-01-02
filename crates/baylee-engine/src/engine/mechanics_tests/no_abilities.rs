//! `Filter::WithAbility(NamedAbility::Any)`: what an enchantment for
//! creatures with no abilities reaches, and what takes one out of its reach.

use super::*;
use baylee_cards_dsl::{
    ActivationZone, Filter, Modifier, NamedAbility, activated, cost, static_ability,
};

const GLYPHS: u32 = 99_805;
const PLAIN: u32 = 99_806;
const FLIER: u32 = 99_807;
const CYCLER: u32 = 99_808;
const CONVOKER: u32 = 99_809;
const GROVE: u32 = 99_810;
const CHAINS: u32 = 99_811;
const WINGS: u32 = 99_812;
const FLOOD: u32 = 99_813;
const SILENCE: u32 = 99_814;
const LENDER: u32 = 99_824;

static WITH_NONE: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::WithAbility(NamedAbility::Any)),
]);

static HELPS: &[AbilityDef] = &[static_ability!(WITH_NONE, Modifier::ModifyPT(2, 2))];
static CYCLES: &[AbilityDef] = &[activated!(
    cost!("{2}", DiscardSelf),
    &[Effect::draw(1)],
    zone = ActivationZone::Hand
)];
static NO_BLOCKS: &[AbilityDef] = &[static_ability!(
    Filter::CREATURE,
    Modifier::AddKeyword(KeywordSet::CANT_BLOCK)
)];
static GIVES_FLYING: &[AbilityDef] = &[static_ability!(
    Filter::CREATURE,
    Modifier::AddKeyword(KeywordSet::FLYING)
)];
static GIVES_CASCADE: &[AbilityDef] =
    &[static_ability!(Filter::CREATURE, Modifier::GrantCascade(1))];
static TAKES_ALL: &[AbilityDef] = &[static_ability!(
    Filter::CREATURE,
    Modifier::LoseAllAbilities
)];

/// The power of each creature beside the glyphs and `other`.
fn powers(other: Option<u32>) -> [i16; 5] {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let enchantment = |name| face(name, "{2}", TypeSet::ENCHANTMENT);
    let mut convoker = creature_face("Convoker", "{3}", 1, 1);
    convoker.convoke = true;
    let mut grove = creature_face("Grove", "", 1, 1);
    grove.types = TypeSet::CREATURE.union(TypeSet::LAND);
    grove.subtypes = &[baylee_core::generated::subtypes::land::FOREST];
    let creatures = [PLAIN, FLIER, CYCLER, CONVOKER, GROVE];
    let field: Vec<u32> = creatures.into_iter().chain([GLYPHS]).chain(other).collect();
    let engine = bench_now(
        17,
        vec![
            of(GLYPHS, enchantment("Glyphs"), HELPS),
            of(PLAIN, creature_face("Plain", "{1}", 1, 1), &[]),
            card(
                FLIER,
                creature_face("Flier", "{1}", 1, 1),
                KeywordSet::FLYING,
                &[],
            ),
            of(CYCLER, creature_face("Cycler", "{1}", 1, 1), CYCLES),
            of(CONVOKER, convoker, &[]),
            of(GROVE, grove, &[]),
            of(CHAINS, enchantment("Chains"), NO_BLOCKS),
            of(WINGS, enchantment("Wings"), GIVES_FLYING),
            of(FLOOD, enchantment("Flood"), GIVES_CASCADE),
            of(SILENCE, enchantment("Silence"), TAKES_ALL),
        ],
        [Seat::with(&field), Seat::default()],
    );
    creatures.map(|index| {
        let id = the(&engine, ZoneLocation::Battlefield, index);
        let now = engine.state().object(id).unwrap().characteristics();
        now.power.unwrap()
    })
}

/// A keyword, an ability for another zone, a way to pay and the mana ability
/// of a basic land type are all abilities (CR 113.3, 305.6).
#[test]
fn only_a_creature_that_prints_none_is_reached() {
    assert_eq!(powers(None), [3, 1, 1, 1, 1]);
}

/// "Can't block" states a quality and grants nothing; "has flying" grants
/// (CR 113.12), and so does what no keyword bit shows.
#[test]
fn what_an_effect_grants_counts_and_what_it_says_does_not() {
    assert_eq!(powers(Some(CHAINS)), [3, 1, 1, 1, 1]);
    assert_eq!(powers(Some(WINGS)), [1; 5]);
    assert_eq!(powers(Some(FLOOD)), [1; 5]);
}

/// What lost its abilities has none (CR 613.1f).
#[test]
fn a_creature_that_lost_them_is_reached() {
    assert_eq!(powers(Some(SILENCE)), [3; 5]);
}

static LENDS: &[AbilityDef] = &[free(
    &[Effect::PumpTarget {
        power: baylee_cards_dsl::Amount::Fixed(0),
        toughness: baylee_cards_dsl::Amount::Fixed(0),
        keywords: KeywordSet::FLYING,
        duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
    }],
    Some(baylee_cards_dsl::TargetReq::one(
        baylee_cards_dsl::TargetSpec::Object(&Filter::CREATURE),
    )),
)];

/// Abilities are given before power and toughness are counted (CR 613.1f,
/// 613.1g), so the creature is out of reach at once and back with the turn's
/// end.
#[test]
fn flying_for_a_turn_counts_for_that_turn() {
    let of = |index, face, abilities| card(index, face, KeywordSet::EMPTY, abilities);
    let enchantment = |name| face(name, "{2}", TypeSet::ENCHANTMENT);
    let mut engine = bench_now(
        17,
        vec![
            of(GLYPHS, enchantment("Glyphs"), HELPS),
            of(LENDER, enchantment("Lender"), LENDS),
            of(PLAIN, creature_face("Plain", "{1}", 1, 1), &[]),
        ],
        [Seat::with(&[GLYPHS, LENDER, PLAIN]), Seat::default()],
    );
    to_main(&mut engine, me());
    let [lender, plain] = [LENDER, PLAIN].map(|i| the(&engine, ZoneLocation::Battlefield, i));
    let power = |engine: &Bench| {
        let now = engine.state().object(plain).unwrap().characteristics();
        now.power.unwrap()
    };
    assert_eq!(power(&engine), 3);
    activate(&mut engine, me(), lender, 0);
    let action = PlayerAction::ChooseTargets {
        objects: vec![plain],
        players: Vec::new(),
    };
    engine.apply(me(), action).expect("offered");
    settle(&mut engine, me());
    assert_eq!(power(&engine), 1);
    to_main(&mut engine, them());
    assert_eq!(power(&engine), 3);
}
