//! Orb of Dragonkind as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SPEND1: Filter = Filter::HasSubtype(subtypes::creature::DRAGON);

static DIG2: Filter = Filter::HasSubtype(subtypes::creature::DRAGON);

card!(
    index = index::ORB_OF_DRAGONKIND,
    oracle_id = "d9c36ed5-629c-4709-bff5-2f10fcde608a",
    scryfall_id = "9a1c2cdd-353c-4747-bf0e-b995dd37ffca",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Orb of Dragonkind",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        mana_ability!(
            cost!("{1}", TapSelf),
            &[
                Effect::mana_combination(ALL_MANA_COLORS, Amount::Fixed(2)).restricted_for(
                    &SPEND1,
                    SpendRider::None,
                    ManaUse::SpellsOrAbilities
                )
            ]
        ),
        activated!(
            cost!("{R}", TapSelf, SacrificeSelf),
            &[Effect::LookAtTopFind {
                found: Find::HAND,
                count: 7,
                filter: &DIG2,
                random: true
            }]
        ),
    ],
);
