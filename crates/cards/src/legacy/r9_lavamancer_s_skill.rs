//! Lavamancer's Skill as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GRANTED_ACTIVATED_1: AbilityDef = activated!(
    Cost::TAP,
    &[Effect::DealDamage {
        amount: Amount::Fixed(1),
        target: TargetSpec::Object(&Filter::CREATURE)
    }],
    target = Some(TargetSpec::Object(&Filter::CREATURE))
);

static GRANTED_ACTIVATED_2: AbilityDef = activated!(
    Cost::TAP,
    &[Effect::DealDamage {
        amount: Amount::Fixed(2),
        target: TargetSpec::Object(&Filter::CREATURE)
    }],
    target = Some(TargetSpec::Object(&Filter::CREATURE))
);

card!(
    index = index::LAVAMANCER_S_SKILL,
    oracle_id = "e7819a6d-a518-4400-8e30-2a528878fd8a",
    scryfall_id = "0d4dd156-a2c1-4fab-b9f4-3302a4e8835a",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lavamancer's Skill",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::GrantActivatedDefinition(&GRANTED_ACTIVATED_1)
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::AttachedToBySource,
                Filter::HasSubtype(subtypes::creature::WIZARD)
            ]),
            Modifier::GrantActivatedDefinition(&GRANTED_ACTIVATED_2)
        ),
    ],
);
