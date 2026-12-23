//! Groom's Finery — {1}{B} — Artifact — Equipment
//! Oracle: Equipped creature gets +2/+0. It gets an additional +0/+2 and has deathtouch as long as an Equipment named Bride's Gown is attached to a creature you control.
//! Oracle: Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
//! Set: VOW #117 — Innistrad: Crimson Vow | Scryfall ID: 43bc65cf-4444-4db3-9bb3-a7d91e560470 | Oracle ID: b7d2feda-1a0e-4b62-be6d-a8dec7d8ea31
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BEARER: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]);
static WORN_GOWN: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::Named("Bride's Gown"),
    Filter::AttachedTo(&Filter::YOUR_CREATURE),
]);

card!(
    index = index::GROOM_S_FINERY,
    oracle_id = "b7d2feda-1a0e-4b62-be6d-a8dec7d8ea31",
    scryfall_id = "43bc65cf-4444-4db3-9bb3-a7d91e560470",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Groom's Finery",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(BEARER, Modifier::ModifyPT(2, 0)),
        static_ability!(
            BEARER,
            Modifier::ModifyPT(0, 2),
            condition = Some(Condition::BattlefieldCount(&WORN_GOWN, 1))
        ),
        static_ability!(
            BEARER,
            Modifier::AddKeyword(KeywordSet::DEATHTOUCH),
            condition = Some(Condition::BattlefieldCount(&WORN_GOWN, 1))
        ),
        equip!(cost!("{2}")),
    ],
);
