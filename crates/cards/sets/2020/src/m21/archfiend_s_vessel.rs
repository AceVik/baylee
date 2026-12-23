//! Archfiend's Vessel — {B} — Creature — Human Cleric
//! Oracle: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Oracle: When this creature enters, if it entered from your graveyard or you cast it from your graveyard, exile it. If you do, create a 5/5 black Demon creature token with flying.
//! Set: J25 #398 — Foundations Jumpstart | Scryfall ID: b20e33cb-202f-4973-8c83-c75faf908672 | Oracle ID: 62c240ac-f2dd-4e39-9e82-50307efa833e
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ARCHFIEND_S_VESSEL,
    oracle_id = "62c240ac-f2dd-4e39-9e82-50307efa833e",
    scryfall_id = "b20e33cb-202f-4973-8c83-c75faf908672",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::LIFELINK,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Archfiend's Vessel",
        mana_cost = mana!("{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::CLERIC],
        power = Some(1),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefieldFromGraveyardOrCast(&Filter::This),
        &[Effect::CaptureAffected {
            first: &[Effect::ExileSource],
            then: &[Effect::IfCondition {
                condition: Condition::AmountAtLeast(Amount::RememberedCount, 1),
                then: &[Effect::CreateToken {
                    token: &generated_tokens::DEMON_5_5_BLACK_FLYING
                }],
                otherwise: &[]
            }]
        }]
    ),],
);
