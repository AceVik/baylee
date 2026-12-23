//! Skizzik Surger — {4}{R}{R} — Creature — Elemental
//! Oracle: Haste
//! Oracle: Echo—Sacrifice two lands. (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! Set: FUT #120 — Future Sight | Scryfall ID: 4b232c36-bff1-4f5e-98a6-ce6a98591aa6 | Oracle ID: ded349de-0599-4744-ad3e-aec95caf9f99
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SKIZZIK_SURGER,
    oracle_id = "ded349de-0599-4744-ad3e-aec95caf9f99",
    scryfall_id = "4b232c36-bff1-4f5e-98a6-ce6a98591aa6",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::HASTE,
    faces = &[face!(
        name = "Skizzik Surger",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELEMENTAL],
        power = Some(6),
        toughness = Some(4),
    ),],
    abilities = &[
        // Echo with a price that is no mana (CR 702.30a).
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[Effect::PlayerMaySacrificeNOr {
                player: PlayerRel::You,
                filter: &Filter::LAND,
                count: 2,
                effect: &Effect::SacrificeSelf
            }],
            condition = Some(Condition::SourceCameUnderYourControlSinceYourLastUpkeep)
        ),
    ],
);
