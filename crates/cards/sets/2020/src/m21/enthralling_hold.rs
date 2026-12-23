//! Enthralling Hold — {3}{U}{U} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: You can't choose an untapped creature as this spell's target as you cast it.
//! Oracle: You control enchanted creature.
//! Set: M21 #49 — Core Set 2021 | Scryfall ID: d3bc7176-abe0-47cf-a242-cf22a1f590be | Oracle ID: 2f94cb83-1f48-4293-b219-67830c074aeb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "You can't choose an untapped creature as this spell's target as you cast
/// it." Once it is cast it asks no more (CR 608.2b), and neither does the Aura.
static A_TAPPED_ONE: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Is(Trait::TappedAsSpellIsCast)]);

card!(
    index = index::ENTHRALLING_HOLD,
    oracle_id = "2f94cb83-1f48-4293-b219-67830c074aeb",
    scryfall_id = "d3bc7176-abe0-47cf-a242-cf22a1f590be",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Enthralling Hold",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&A_TAPPED_ONE)))
        ),
        static_ability!(Filter::AttachedToBySource, Modifier::GainControl),
    ],
);
