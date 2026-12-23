//! Yasharn, Implacable Earth — {2}{G}{W} — Legendary Creature — Elemental Boar
//! Oracle: When Yasharn enters, search your library for a basic Forest card and a basic Plains card, reveal those cards, put them into your hand, then shuffle.
//! Oracle: Players can't pay life or sacrifice nonland permanents to cast spells or activate abilities.
//! Set: ZNR #240 — Zendikar Rising | Scryfall ID: 12878fbd-dbe5-44bc-9f34-38fd374ec10a | Oracle ID: 6dc23410-4d8f-4c8a-92b4-a8b3fae1af4e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BASIC_FOREST: Filter = Filter::And(&[
    Filter::BASIC_LAND,
    Filter::HasSubtype(subtypes::land::FOREST),
]);
static BASIC_PLAINS: Filter = Filter::And(&[
    Filter::BASIC_LAND,
    Filter::HasSubtype(subtypes::land::PLAINS),
]);

card!(
    index = index::YASHARN_IMPLACABLE_EARTH,
    oracle_id = "6dc23410-4d8f-4c8a-92b4-a8b3fae1af4e",
    scryfall_id = "12878fbd-dbe5-44bc-9f34-38fd374ec10a",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Yasharn, Implacable Earth",
        mana_cost = mana!("{2}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::BOAR],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::SearchLibraryEach {
                filters: &[&BASIC_FOREST, &BASIC_PLAINS],
                find: &Find::HAND,
                optional: false,
            }]
        ),
        static_ability!(
            Filter::Any,
            Modifier::Rule(StaticRule::CantPayWith(CostBan {
                life: true,
                life_for_mana: true,
                sacrifice: Some(&Filter::NONLAND),
            }))
        ),
    ],
);
