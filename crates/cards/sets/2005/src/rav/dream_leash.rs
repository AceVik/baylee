//! Dream Leash — {3}{U}{U} — Enchantment — Aura
//! Oracle: Enchant permanent
//! Oracle: You can't choose an untapped permanent as this spell's target as you cast it.
//! Oracle: You control enchanted permanent.
//! Set: RAV #45 — Ravnica: City of Guilds | Scryfall ID: 0de4fa3d-a144-4918-b032-7495ab2e1c8c | Oracle ID: b7fde102-7b89-48c7-818c-bdf0eb33c2ee
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "You can't choose an untapped permanent as this spell's target as you cast
/// it." Once it is cast it asks no more (CR 608.2b), and neither does the Aura.
static A_TAPPED_ONE: Filter = Filter::Is(Trait::TappedAsSpellIsCast);

card!(
    index = index::DREAM_LEASH,
    oracle_id = "b7fde102-7b89-48c7-818c-bdf0eb33c2ee",
    scryfall_id = "0de4fa3d-a144-4918-b032-7495ab2e1c8c",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dream Leash",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::Any)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&A_TAPPED_ONE)))
        ),
        static_ability!(Filter::AttachedToBySource, Modifier::GainControl),
    ],
);
