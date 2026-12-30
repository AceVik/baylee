//! Sidisi, Undead Vizier before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SIDISI_UNDEAD_VIZIER,
    oracle_id = "3406db41-6b95-48fc-b58e-4476220fd34d",
    scryfall_id = "6ea5dbba-6114-4d97-9363-817ab9e896d3",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::DEATHTOUCH.union(KeywordSet::EXPLOIT),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Sidisi, Undead Vizier",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ZOMBIE, subtypes::creature::SNAKE],
        power = Some(4),
        toughness = Some(6),
    ),],
    abilities = &[triggered!(
        Trigger::EXPLOITED_THIS,
        &[Effect::MayDo {
            effects: &[Effect::SearchLibrary {
                filter: &Filter::Any,
                finds: &[Find::HAND],
                optional: true
            }]
        }]
    ),],
);
