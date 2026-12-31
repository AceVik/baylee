//! Broodcaller Scourge before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::DRAGON),
    Filter::ControlledByYou,
]);

static PUT_FROM_HAND2: Filter = Filter::And(&[
    Filter::HasType(
        TypeSet::ARTIFACT
            .union(TypeSet::BATTLE)
            .union(TypeSet::CREATURE)
            .union(TypeSet::ENCHANTMENT)
            .union(TypeSet::LAND)
            .union(TypeSet::PLANESWALKER),
    ),
    Filter::CmcAtMostAmount(&Amount::EventAmount),
]);

card!(
    index = index::BROODCALLER_SCOURGE,
    oracle_id = "16aa790a-8f7c-401c-9d43-dc9440a6f585",
    scryfall_id = "6fc0a74b-0b8a-4c70-87f2-f9f2625d5ff2",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Broodcaller Scourge",
        mana_cost = mana!("{5}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(5),
        toughness = Some(7),
    ),],
    abilities = &[triggered!(
        Trigger::OneOrMoreDealCombatDamageToPlayer(&TRIGGER1),
        &[Effect::PutFromHandOntoBattlefield {
            tapped: false,
            filter: &PUT_FROM_HAND2,
            mana_value: None,
            optional: true
        }]
    ),],
);
