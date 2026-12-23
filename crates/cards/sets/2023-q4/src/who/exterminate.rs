//! Exterminate! — {2}{B} — Sorcery
//! Oracle: Replicate—Tap an untapped Dalek you control. (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
//! Oracle: Destroy target creature. Its controller loses 3 life.
//! Set: WHO #68 — Doctor Who | Scryfall ID: da54bbfd-48d8-4b1f-9336-e45be7e0b0e5 | Oracle ID: 90b540ab-b05a-4d29-b896-7ff5da0b101d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "An untapped Dalek you control".
static A_DALEK: Filter = Filter::HasSubtype(subtypes::creature::DALEK);

card!(
    index = index::EXTERMINATE,
    oracle_id = "90b540ab-b05a-4d29-b896-7ff5da0b101d",
    scryfall_id = "da54bbfd-48d8-4b1f-9336-e45be7e0b0e5",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Exterminate!",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::SORCERY,
        chosen_costs = &[ChosenCost::AnyNumber {
            each: CostPart::TapOther(&A_DALEK),
            less: 0,
            copies: true,
        }],
    ),],
    abilities = &[spell!(
        &[
            Effect::destroy(TargetSpec::Object(&Filter::CREATURE)),
            Effect::LoseLife {
                amount: Amount::Fixed(3),
                target: PlayerRel::ControllerOfTarget
            },
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
