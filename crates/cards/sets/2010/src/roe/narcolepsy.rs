//! Narcolepsy — {1}{U} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: At the beginning of each upkeep, if enchanted creature is untapped, tap it.
//! Set: JMP #159 — Jumpstart | Scryfall ID: 95681c43-ba2e-41a5-8a51-e66db8ec6cb9 | Oracle ID: 3da1412e-a72c-4da1-8848-37145ca6614a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::NARCOLEPSY,
    oracle_id = "3da1412e-a72c-4da1-8848-37145ca6614a",
    scryfall_id = "95681c43-ba2e-41a5-8a51-e66db8ec6cb9",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Narcolepsy",
        mana_cost = mana!("{1}{U}"),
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
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::TapAll {
                filter: &Filter::AttachedToBySource
            }],
            condition = Some(Condition::AttachedMatches(&Filter::Not(&Filter::Tapped)))
        ),
    ],
);
