//! Street Savvy — {G} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: Enchanted creature gets +0/+2 and can block creatures with landwalk abilities as though they didn't have those abilities.
//! Set: DIS #97 — Dissension | Scryfall ID: 19b5b4fc-e1de-4520-9524-f9c4aa89b252 | Oracle ID: 5d13386e-faac-4440-96c3-11c60872ceec
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::STREET_SAVVY,
    oracle_id = "5d13386e-faac-4440-96c3-11c60872ceec",
    scryfall_id = "19b5b4fc-e1de-4520-9524-f9c4aa89b252",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Street Savvy",
        mana_cost = mana!("{G}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(0, 2)),
        static_ability!(
            Filter::AttachedToBySource,
            Modifier::Rule(StaticRule::InCombat(CombatRule::BlocksDespiteLandwalk))
        ),
    ],
);
