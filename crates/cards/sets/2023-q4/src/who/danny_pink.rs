//! Danny Pink — {3}{U} — Legendary Creature — Human Soldier Advisor
//! Oracle: Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
//! Oracle: Creatures you control have "Whenever one or more counters are put on this creature for the first time each turn, draw a card."
//! Set: WHO #39 — Doctor Who | Scryfall ID: bf5e0a50-304c-4b3f-b5f7-1ca1213c0282 | Oracle ID: 92cda790-7907-47d1-8e5a-d3364c1e881f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static DRAWS_WITH_ITS_FIRST: AbilityDef =
    triggered!(Trigger::FirstCountersPut(&Filter::This), &[Effect::draw(1)]);

card!(
    index = index::DANNY_PINK,
    oracle_id = "92cda790-7907-47d1-8e5a-d3364c1e881f",
    scryfall_id = "bf5e0a50-304c-4b3f-b5f7-1ca1213c0282",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::MENTOR,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Danny Pink",
        mana_cost = mana!("{3}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::SOLDIER,
            subtypes::creature::ADVISOR
        ],
        power = Some(4),
        toughness = Some(3),
    ),],
    abilities = &[static_ability!(
        Filter::YOUR_CREATURE,
        Modifier::GrantTriggeredDefinition(&DRAWS_WITH_ITS_FIRST)
    )],
);
