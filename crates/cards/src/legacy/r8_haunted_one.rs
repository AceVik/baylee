//! Haunted One before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUMP_ALL1: Filter = Filter::And(&[
    Filter::SharesCreatureTypeWith(&Filter::This),
    Filter::ControlledByYou,
]);

static GRANTED_TRIGGER_2: AbilityDef = triggered!(
    Trigger::BecomesTapped(&Filter::This),
    &[Effect::PumpFilter {
        filter: &PUMP_ALL1,
        controlled_by: None,
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(0),
        keywords: KeywordSet::UNDYING,
        duration: Duration::UntilEndOfTurn
    }]
);

card!(
    index = index::HAUNTED_ONE,
    oracle_id = "689cd6a8-8be0-49a6-9758-a81cc9f55cc8",
    scryfall_id = "dc53b1af-0f4a-4475-a131-27cb5d5b0cf1",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Haunted One",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::ENCHANTMENT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::enchantment::BACKGROUND],
    ),],
    abilities = &[static_ability!(
        Filter::And(&[Filter::CREATURE, Filter::IsCommander, Filter::OwnedByYou]),
        Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_2)
    ),],
);
