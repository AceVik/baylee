//! Mirror-Shield Hoplite — {R}{W} — Creature — Human Soldier
//! Oracle: Vigilance
//! Oracle: Whenever a creature you control becomes the target of a backup ability, copy that ability. You may choose new targets for the copy. This ability triggers only once each turn.
//! Set: MOM #247 — March of the Machine | Scryfall ID: 49a5e7de-43cc-488b-99a4-7d173b42d5dc | Oracle ID: 23f01235-b5a5-4b2e-a90b-b49fc0c7b18d
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MIRROR_SHIELD_HOPLITE,
    oracle_id = "23f01235-b5a5-4b2e-a90b-b49fc0c7b18d",
    scryfall_id = "49a5e7de-43cc-488b-99a4-7d173b42d5dc",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::White]),
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mirror-Shield Hoplite",
        mana_cost = mana!("{R}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::BecomesTargetEx {
            target: Some(&Filter::YOUR_CREATURE),
            you: false,
            any_player: false,
            source: TargetSourceKind::BackupAbility,
            source_controller: None,
            first_time_each_turn: false
        },
        &[Effect::CopyEventSpellOrAbility],
        once_per_turn = true
    )],
);
