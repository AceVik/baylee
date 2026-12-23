//! Bride's Gown — {1}{W} — Artifact — Equipment
//! Oracle: Equipped creature gets +2/+0. It gets an additional +0/+2 and has first strike as long as an Equipment named Groom's Finery is attached to a creature you control.
//! Oracle: Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
//! Set: VOW #4 — Innistrad: Crimson Vow | Scryfall ID: b3e5dbbe-ca99-41a5-901d-511b9f3ccea6 | Oracle ID: 63e6c80a-a7c7-4c98-b760-271c36425dd1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BEARER: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]);
static WORN_FINERY: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::Named("Groom's Finery"),
    Filter::AttachedTo(&Filter::YOUR_CREATURE),
]);

card!(
    index = index::BRIDE_S_GOWN,
    oracle_id = "63e6c80a-a7c7-4c98-b760-271c36425dd1",
    scryfall_id = "b3e5dbbe-ca99-41a5-901d-511b9f3ccea6",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bride's Gown",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(BEARER, Modifier::ModifyPT(2, 0)),
        static_ability!(
            BEARER,
            Modifier::ModifyPT(0, 2),
            condition = Some(Condition::BattlefieldCount(&WORN_FINERY, 1))
        ),
        static_ability!(
            BEARER,
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE),
            condition = Some(Condition::BattlefieldCount(&WORN_FINERY, 1))
        ),
        equip!(cost!("{2}")),
    ],
);
