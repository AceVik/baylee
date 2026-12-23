//! Tilonalli's Skinshifter — {2}{R} — Creature — Human Shaman
//! Oracle: Haste
//! Oracle: Whenever this creature attacks, it becomes a copy of another target nonlegendary attacking creature until end of turn.
//! Set: XLN #170 — Ixalan | Scryfall ID: aab2765d-cfc4-4381-8cce-adce5aaf05ad | Oracle ID: 23df9146-9fce-4769-b017-87aa36c79300
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ANOTHER_ATTACKER: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Attacking,
    Filter::Another,
    Filter::Not(&Filter::HasSupertype(SupertypeSet::LEGENDARY)),
]);

card!(
    index = index::TILONALLI_S_SKINSHIFTER,
    oracle_id = "23df9146-9fce-4769-b017-87aa36c79300",
    scryfall_id = "aab2765d-cfc4-4381-8cce-adce5aaf05ad",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tilonalli's Skinshifter",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SHAMAN],
        power = Some(0),
        toughness = Some(1)
    )],
    abilities = &[triggered!(
        Trigger::Attacks(&Filter::This),
        &[Effect::BecomeCopy {
            subject: TargetSlot::This,
            subject_filter: None,
            original: TargetSpec::Object(&ANOTHER_ATTACKER),
            original_is_second_target: false,
            until_eot: true,
            mods: &[]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&ANOTHER_ATTACKER)))
    )],
);
