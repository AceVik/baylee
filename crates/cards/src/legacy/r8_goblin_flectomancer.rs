//! Goblin Flectomancer before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::GOBLIN_FLECTOMANCER,
    oracle_id = "7c3171da-7a95-4f8e-ba30-c31af21c1828",
    scryfall_id = "8170c05b-826c-4879-b202-29eec6f955ea",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Goblin Flectomancer",
        mana_cost = mana!("{U}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GOBLIN, subtypes::creature::WIZARD],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        cost!(SacrificeSelf),
        &[Effect::MayDo {
            effects: &[Effect::ChooseNewTargets]
        }],
        target = Some(TargetSpec::Spell(&Filter::INSTANT_OR_SORCERY))
    ),],
);
