//! Terastodon — {6}{G}{G} — Creature — Elephant
//! Oracle: When this creature enters, you may destroy up to three target noncreature permanents. For each permanent put into a graveyard this way, its controller creates a 3/3 green Elephant creature token.
//! Set: C21 #207 — Commander 2021 | Scryfall ID: 63195796-197e-47ec-85f0-d4ec0065f6e6 | Oracle ID: 17975a20-2c13-4325-be1e-0bcda5063a2d
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::TERASTODON,
    oracle_id = "17975a20-2c13-4325-be1e-0bcda5063a2d",
    scryfall_id = "63195796-197e-47ec-85f0-d4ec0065f6e6",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Terastodon",
        mana_cost = mana!("{6}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEPHANT],
        power = Some(9),
        toughness = Some(9),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::MayDo {
            effects: &[Effect::CaptureAffected {
                first: &[Effect::destroy(TargetSpec::Object(&Filter::NONCREATURE))],
                then: &[Effect::ForEachRemembered {
                    filter: &Filter::InZone(ZoneRef::Graveyard),
                    effects: &[Effect::CreateTokensFor {
                        player: PlayerRel::EventPlayer,
                        token: &generated_tokens::ELEPHANT_3_3_GREEN,
                        amount: Amount::Fixed(1)
                    }]
                }]
            }]
        }],
        targets = Some(TargetReq::up_to(
            TargetSpec::Object(&Filter::NONCREATURE),
            3
        ))
    ),],
);
