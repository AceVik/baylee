//! Dalakos, Crafter of Wonders as rules revision 2 holds it: the definition the
//! reader wrote before reader rules this file had not been regenerated through,
//! until the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DALAKOS_CRAFTER_OF_WONDERS,
    oracle_id = "211814a5-195d-41c6-b96c-4c26b2cbb33c",
    scryfall_id = "57ea0ba2-3ccf-4313-ad1d-161272c48851",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Dalakos, Crafter of Wonders",
        mana_cost = mana!("{1}{U}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::MERFOLK, subtypes::creature::ARTIFICER],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[
        mana_ability!(&[Effect::mana(ManaColor::Colorless, 2).restricted_for(
            &Filter::ARTIFACT,
            SpendRider::None,
            ManaUse::SpellsOrAbilities
        )]),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::ControlledByYou, Filter::Equipped]),
            Modifier::AddKeyword(KeywordSet::FLYING.union(KeywordSet::HASTE))
        ),
    ],
);
