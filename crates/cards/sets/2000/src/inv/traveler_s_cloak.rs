//! Traveler's Cloak — {2}{U} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: As this Aura enters, choose a land type.
//! Oracle: When this Aura enters, draw a card.
//! Oracle: Enchanted creature has landwalk of the chosen type. (It can't be blocked as long as defending player controls a land of that type.)
//! Set: CNS #109 — Conspiracy | Scryfall ID: c29e4a61-8f84-4c19-909d-6aebb3b9ab9b | Oracle ID: 5241182d-e2ca-4b31-809f-fbff2822dbf6
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;
use baylee_core::generated::subtypes::land;
use baylee_core::ids::SubtypeId;

static ALL_LAND_SUBTYPES: &[SubtypeId] = &[
    land::CAVE,
    land::CLOUD,
    land::DESERT,
    land::FOREST,
    land::GATE,
    land::ISLAND,
    land::LAIR,
    land::LOCUS,
    land::MINE,
    land::MOUNTAIN,
    land::PLAINS,
    land::PLANET,
    land::POWER_PLANT,
    land::SPHERE,
    land::SWAMP,
    land::TOWER,
    land::TOWN,
    land::URZA_S,
];

card!(
    index = index::TRAVELER_S_CLOAK,
    oracle_id = "5241182d-e2ca-4b31-809f-fbff2822dbf6",
    scryfall_id = "c29e4a61-8f84-4c19-909d-6aebb3b9ab9b",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Traveler's Cloak",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
        enter_modifiers = &[EnterModifier::ChooseSubtypeFrom(ALL_LAND_SUBTYPES)],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(Trigger::ETB, &[Effect::draw(1)]),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::LandwalkMatching(&Filter::And(&[
                Filter::LAND,
                Filter::MatchesChosenTypeOfSource,
            ]))
        ),
    ],
);
