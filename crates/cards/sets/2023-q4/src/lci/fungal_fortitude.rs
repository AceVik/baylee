//! Fungal Fortitude — {1}{B} — Enchantment — Aura
//! Oracle: Flash
//! Oracle: Enchant creature
//! Oracle: Enchanted creature gets +2/+0.
//! Oracle: When enchanted creature dies, return it to the battlefield tapped under its owner's control.
//! Set: LCI #106 — The Lost Caverns of Ixalan | Scryfall ID: 9d2bd0ca-521c-45d9-85ed-2f36f583408e | Oracle ID: cf73d2e7-584f-41d0-8fc7-50d886dcf9fe
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::FUNGAL_FORTITUDE,
    oracle_id = "cf73d2e7-584f-41d0-8fc7-50d886dcf9fe",
    scryfall_id = "9d2bd0ca-521c-45d9-85ed-2f36f583408e",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::FLASH,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Fungal Fortitude",
        mana_cost = mana!("{1}{B}"),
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
        static_ability!(Filter::AttachedToBySource, Modifier::ModifyPT(2, 0)),
        triggered!(
            Trigger::Dies(&Filter::AttachedToBySource),
            &[Effect::MoveAndModify {
                subject: MoveSubject::Target(TargetSpec::EventObject),
                expected_origin: Some(ZoneRef::Graveyard),
                blink: false,
                owner_control: true,
                tapped: true,
                face: None,
                counters: None,
                modifiers: &[],
                duration: Duration::Indefinitely,
                attach_source: false,
                when_source_leaves: None
            }]
        ),
    ],
);
