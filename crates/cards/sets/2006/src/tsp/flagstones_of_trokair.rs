//! Flagstones of Trokair — (no cost) — Legendary Land
//! Oracle: {T}: Add {W}.
//! Oracle: When Flagstones of Trokair is put into a graveyard from the battlefield, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.
//! Set: TSR #278 — Time Spiral Remastered | Scryfall ID: a0acea27-88de-4d27-8da2-8f82439526a1 | Oracle ID: f73979bb-91a5-4388-b70b-0cd7a4e14291
// IMPLEMENTED — {T} for {W}, and when put into a graveyard from the battlefield, you may search for a Plains card and put it onto the battlefield tapped.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes::land;

static PLAINS: Filter = Filter::HasSubtype(land::PLAINS);

card!(
    index = index::FLAGSTONES_OF_TROKAIR,
    oracle_id = "f73979bb-91a5-4388-b70b-0cd7a4e14291",
    scryfall_id = "a0acea27-88de-4d27-8da2-8f82439526a1",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Flagstones of Trokair",
        types = TypeSet::LAND,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[
        mana_ability!(&[Effect::mana(ManaColor::White, 1)]),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::MayDo {
                effects: &[Effect::SearchLibrary {
                    filter: &PLAINS,
                    finds: &[Find::BATTLEFIELD_TAPPED],
                    optional: false,
                }],
            }],
        ),
    ],
);
