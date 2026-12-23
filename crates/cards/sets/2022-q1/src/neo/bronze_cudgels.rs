//! Bronze Cudgels — {1} — Artifact — Equipment
//! Oracle: {2}: Until end of turn, equipped creature gets +X/+0, where X is the number of times this ability has resolved this turn.
//! Oracle: Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
//! Set: NEO #240 — Kamigawa: Neon Dynasty | Scryfall ID: 45fa226c-cc31-4c22-a167-40985706557b | Oracle ID: 82ebd4fa-9db1-4723-8305-8b8a9ce958e2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::BRONZE_CUDGELS,
    oracle_id = "82ebd4fa-9db1-4723-8305-8b8a9ce958e2",
    scryfall_id = "45fa226c-cc31-4c22-a167-40985706557b",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bronze Cudgels",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        activated!(
            cost!("{2}"),
            &[Effect::PumpFilter {
                filter: &Filter::AttachedToBySource,
                controlled_by: None,
                power: Amount::ResolutionsThisTurn,
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        ),
        equip!(cost!("{1}")),
    ],
);
