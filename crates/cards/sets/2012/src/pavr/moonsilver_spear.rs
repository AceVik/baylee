//! Moonsilver Spear — {4} — Artifact — Equipment
//! Oracle: Equipped creature has first strike.
//! Oracle: Whenever equipped creature attacks, create a 4/4 white Angel creature token with flying.
//! Oracle: Equip {4}
//! Set: AFC #212 — Forgotten Realms Commander | Scryfall ID: a4ace878-6d15-4276-9bfb-2f23667c6d7e | Oracle ID: d99bcf62-db93-40db-8844-3d0af0756a0c
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static EQUIPPED: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]);

card!(
    index = index::MOONSILVER_SPEAR,
    oracle_id = "d99bcf62-db93-40db-8844-3d0af0756a0c",
    scryfall_id = "a4ace878-6d15-4276-9bfb-2f23667c6d7e",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Moonsilver Spear",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(EQUIPPED, Modifier::AddKeyword(KeywordSet::FIRST_STRIKE)),
        triggered!(
            Trigger::Attacks(&Filter::AttachedToBySource),
            &[Effect::CreateToken {
                token: &generated_tokens::ANGEL_4_4_WHITE_FLYING
            }]
        ),
        equip!(cost!("{4}")),
    ],
);
