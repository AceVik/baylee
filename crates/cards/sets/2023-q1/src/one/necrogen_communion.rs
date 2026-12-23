//! Necrogen Communion — {1}{B} — Enchantment — Aura
//! Oracle: Enchant creature you control
//! Oracle: Enchanted creature has toxic 2. (Players dealt combat damage by it also get two poison counters.)
//! Oracle: When enchanted creature dies, return that card to the battlefield under your control.
//! Set: ONE #99 — Phyrexia: All Will Be One | Scryfall ID: 6ac8cd7c-992f-4953-b5bf-42e5a9ff09ad | Oracle ID: ff58459a-0015-4012-86c0-580da4e02676
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::NECROGEN_COMMUNION,
    oracle_id = "ff58459a-0015-4012-86c0-580da4e02676",
    scryfall_id = "6ac8cd7c-992f-4953-b5bf-42e5a9ff09ad",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Necrogen Communion",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::YOUR_CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
        ),
        static_ability!(Filter::AttachedToBySource, Modifier::GrantToxic(2)),
        triggered!(
            Trigger::Dies(&Filter::AttachedToBySource),
            &[Effect::reanimate(TargetSpec::EventObject)]
        ),
    ],
);
