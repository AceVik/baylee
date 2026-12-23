//! Flamekin Harbinger as rules revision 5 holds it: it searches without asking
//! whether to, and a search declined still counts as one. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FLAMEKIN_HARBINGER,
    oracle_id = "d6585e30-4ca0-4701-b274-b24f3508dd97",
    scryfall_id = "2796424c-f6c5-4851-87fb-145a58fe1f60",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Flamekin Harbinger",
        mana_cost = mana!("{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL, subtypes::creature::SHAMAN],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::SearchLibrary {
            filter: &Filter::HasSubtype(subtypes::creature::ELEMENTAL),
            finds: &[Find::TOP_OF_LIBRARY],
            optional: true,
        }]
    )],
);
