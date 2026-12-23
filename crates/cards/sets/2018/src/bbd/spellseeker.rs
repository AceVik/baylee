//! Spellseeker — {2}{U} — Creature — Human Wizard
//! Oracle: When this creature enters, you may search your library for an instant or sorcery card with mana value 2 or less, reveal it, put it into your hand, then shuffle.
//! Set: CMM #120 — Commander Masters | Scryfall ID: a749c591-2fbe-41d8-ac5b-56ebce82d33e | Oracle ID: 47a785ed-8095-4685-8daa-02c4e2b0ffcd
// IMPLEMENTED — ETB optional tutor for cheap instants/sorceries (reveal M3).

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::creature;

static CHEAP_SPELL: Filter = Filter::And(&[
    Filter::Or(&[
        Filter::HasType(TypeSet::INSTANT),
        Filter::HasType(TypeSet::SORCERY),
    ]),
    Filter::CmcAtMost(2),
]);

card!(
    index = index::SPELLSEEKER,
    oracle_id = "47a785ed-8095-4685-8daa-02c4e2b0ffcd",
    scryfall_id = "a749c591-2fbe-41d8-ac5b-56ebce82d33e",
    faces = &[face!(
        name = "Spellseeker",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[creature::HUMAN, creature::WIZARD],
        power = Some(1),
        toughness = Some(1),
    )],
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::MayDo {
            effects: &[Effect::SearchLibrary {
                filter: &CHEAP_SPELL,
                finds: &[Find::HAND],
                optional: false,
            }],
        }]
    )],
);
