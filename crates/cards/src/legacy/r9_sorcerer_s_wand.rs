//! Sorcerer's Wand as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static COND1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::WIZARD)),
]);

static COND2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::WIZARD),
]);

static GRANTED_ACTIVATED_3: AbilityDef = activated!(
    Cost::TAP,
    &[
        Effect::IfCondition {
            condition: Condition::ObjectMatches {
                what: &TargetSpec::ThisObject,
                filter: &COND1
            },
            then: &[Effect::DealDamage {
                amount: Amount::Fixed(1),
                target: TargetSpec::PlayerOrObject(&Filter::PLANESWALKER)
            }],
            otherwise: &[]
        },
        Effect::IfCondition {
            condition: Condition::ObjectMatches {
                what: &TargetSpec::ThisObject,
                filter: &COND2
            },
            then: &[Effect::DealDamage {
                amount: Amount::Fixed(2),
                target: TargetSpec::PlayerOrObject(&Filter::PLANESWALKER)
            }],
            otherwise: &[]
        }
    ],
    target = Some(TargetSpec::PlayerOrObject(&Filter::PLANESWALKER))
);

card!(
    index = index::SORCERER_S_WAND,
    oracle_id = "0edc8ad3-2920-4b25-8a86-98ce216111d1",
    scryfall_id = "69ee3692-54e3-42de-85c6-0a3b5c6a2402",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sorcerer's Wand",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{3}")),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::GrantActivatedDefinition(&GRANTED_ACTIVATED_3)
        ),
    ],
);
