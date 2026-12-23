//! Screams from Within — {1}{B}{B} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: Enchanted creature gets -1/-1.
//! Oracle: When enchanted creature dies, return this card from your graveyard to the battlefield.
//! Set: SOC #119 — Secrets of Strixhaven Commander | Scryfall ID: 27e2a759-971d-455b-845c-2e9b471950bb | Oracle ID: a3b3b9ae-1e48-481d-80a5-7e2a26cf2f50
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SCREAMS_FROM_WITHIN,
    oracle_id = "a3b3b9ae-1e48-481d-80a5-7e2a26cf2f50",
    scryfall_id = "27e2a759-971d-455b-845c-2e9b471950bb",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Screams from Within",
        mana_cost = mana!("{1}{B}{B}"),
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
            Modifier::ModifyPT(-1, -1)
        ),
        triggered!(
            Trigger::Dies(&Filter::AttachedToBySource),
            &[Effect::ReturnSourceFromGraveyard {
                face: None,
                tapped: false,
                owner_control: false,
                counters: None,
            }]
        ),
    ],
);
