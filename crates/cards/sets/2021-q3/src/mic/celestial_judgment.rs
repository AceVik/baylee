//! Celestial Judgment — {4}{W}{W} — Sorcery
//! Oracle: For each different power among creatures on the battlefield, choose a creature with that power. Destroy each creature not chosen this way.
//! Set: MIC #5 — Midnight Hunt Commander | Scryfall ID: 5fd29cd7-9950-49c0-9e71-d6b0f944292c | Oracle ID: d18c40cd-0f38-498b-8882-10381a831751
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NOT_CHOSEN: Filter = Filter::And(&[Filter::CREATURE, Filter::NotRemembered]);

card!(
    index = index::CELESTIAL_JUDGMENT,
    oracle_id = "d18c40cd-0f38-498b-8882-10381a831751",
    scryfall_id = "5fd29cd7-9950-49c0-9e71-d6b0f944292c",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Celestial Judgment",
        mana_cost = mana!("{4}{W}{W}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[Effect::CaptureAffected {
        // One creature for each different power: the choice is as large as the powers are many.
        first: &[Effect::ChooseDistinctPowersOnBattlefield {
            chooser: PlayerRel::You,
            filter: &Filter::CREATURE,
            min: u8::MAX,
            max: Amount::DistinctPowersAmong(&Filter::CREATURE),
            then: &[]
        }],
        then: &[Effect::DestroyAll {
            filter: &NOT_CHOSEN,
            no_regen: false
        }]
    }]),],
);
