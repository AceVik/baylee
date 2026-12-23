//! Hateful Eidolon — {B} — Enchantment Creature — Spirit
//! Oracle: Lifelink
//! Oracle: Whenever an enchanted creature dies, draw a card for each Aura you controlled that was attached to it.
//! Set: SOC #215 — Secrets of Strixhaven Commander | Scryfall ID: ff028d0b-066a-4769-89bc-f267d15eb707 | Oracle ID: a3b39590-34b7-4fd0-877f-748e6df30e88
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ENCHANTED: Filter = Filter::And(&[Filter::CREATURE, Filter::Enchanted]);

card!(
    index = index::HATEFUL_EIDOLON,
    oracle_id = "a3b39590-34b7-4fd0-877f-748e6df30e88",
    scryfall_id = "ff028d0b-066a-4769-89bc-f267d15eb707",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::LIFELINK,
    faces = &[face!(
        name = "Hateful Eidolon",
        mana_cost = mana!("{B}"),
        types = TypeSet::ENCHANTMENT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&ENCHANTED),
        &[Effect::CaptureAttachments {
            of: TargetSpec::EventObject,
            filter: &Filter::HasSubtype(subtypes::enchantment::AURA),
            controlled_by: Some(PlayerRel::You),
            then: &[Effect::DrawCards {
                amount: Amount::RememberedCount
            }]
        }]
    ),],
);
