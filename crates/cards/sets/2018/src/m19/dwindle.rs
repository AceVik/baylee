//! Dwindle — {2}{U} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: Enchanted creature gets -6/-0.
//! Oracle: When enchanted creature blocks, destroy it. (The attacking creature remains blocked.)
//! Set: M19 #53 — Core Set 2019 | Scryfall ID: cb38f190-30f0-49ca-99c3-d3cdf21075e8 | Oracle ID: 48a8fce6-b493-4b1d-8ac8-2a4f4b4781b5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::DWINDLE,
    oracle_id = "48a8fce6-b493-4b1d-8ac8-2a4f4b4781b5",
    scryfall_id = "cb38f190-30f0-49ca-99c3-d3cdf21075e8",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Dwindle",
        mana_cost = mana!("{2}{U}"),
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
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(-6, 0)
        ),
        triggered!(
            Trigger::Blocks(&Filter::AttachedToBySource),
            &[Effect::destroy(TargetSpec::EventObject)]
        ),
    ],
);
