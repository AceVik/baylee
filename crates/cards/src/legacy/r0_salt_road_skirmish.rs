//! Salt Road Skirmish as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::SALT_ROAD_SKIRMISH,
    oracle_id = "f6e72f4e-d6e0-4537-93c1-7045385c8401",
    scryfall_id = "8f529a2e-5102-492e-84ab-68541d83b5a3",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Salt Road Skirmish",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::destroy(TargetSpec::Object(&Filter::CREATURE)),
            Effect::CreateTokenModified {
                token: &generated_tokens::WARRIOR_1_1_RED,
                amount: Amount::Fixed(2),
                tapped: false,
                haste: true
            },
            Effect::AtNextEndStepForCreatedTokens {
                effects: &[Effect::SacrificeEvent]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
