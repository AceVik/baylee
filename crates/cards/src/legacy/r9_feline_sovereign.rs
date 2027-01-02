//! Feline Sovereign as rules revision 9 holds it: a creature type names
//! creatures only, and not kindred permanents. Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::CAT),
    Filter::ControlledByYou,
]);

card!(
    index = index::FELINE_SOVEREIGN,
    oracle_id = "05f0feb6-6783-49fd-acf6-68b44aaff846",
    scryfall_id = "84a9485a-d356-4cbe-b257-b62008a21328",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Feline Sovereign",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::CAT],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::CAT),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ModifyPT(1, 1)
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::CAT),
                Filter::Another,
                Filter::ControlledByYou
            ]),
            Modifier::ProtectionFrom(&Filter::HasSubtype(subtypes::creature::DOG))
        ),
        triggered!(
            Trigger::OneOrMoreDealCombatDamageToPlayer(&TRIGGER1),
            &[Effect::destroy(TargetSpec::ObjectOfEventPlayer(
                &Filter::ARTIFACT_OR_ENCHANTMENT
            ))],
            targets = Some(TargetReq::up_to_one(TargetSpec::ObjectOfEventPlayer(
                &Filter::ARTIFACT_OR_ENCHANTMENT
            )))
        ),
    ],
);
