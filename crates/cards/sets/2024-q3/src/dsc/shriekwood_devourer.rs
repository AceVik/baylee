//! Shriekwood Devourer — {5}{G}{G} — Creature — Treefolk
//! Oracle: Trample
//! Oracle: Whenever you attack with one or more creatures, untap up to X lands, where X is the greatest power among those creatures.
//! Set: DSC #35 — Duskmourn: House of Horror Commander | Scryfall ID: bd73c214-f6b6-49e9-b6e8-af6b1f1fb0f0 | Oracle ID: 56314980-5f18-4b93-a9a0-6002ee8a880c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SHRIEKWOOD_DEVOURER,
    oracle_id = "56314980-5f18-4b93-a9a0-6002ee8a880c",
    scryfall_id = "bd73c214-f6b6-49e9-b6e8-af6b1f1fb0f0",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Shriekwood Devourer",
        mana_cost = mana!("{5}{G}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::TREEFOLK],
        power = Some(7),
        toughness = Some(5)
    )],
    abilities = &[triggered!(
        Trigger::AttackWithThese {
            n: 1,
            filter: &Filter::CREATURE
        },
        &[Effect::ChooseCard {
            chooser: PlayerRel::You,
            zone: ChooseZone::Battlefield,
            filter: &Filter::LAND,
            min: 0,
            max: Amount::GreatestPowerFound,
            movement: ChooseMove::None,
            then: &[Effect::UntapAll {
                filter: &Filter::Reference
            }]
        }]
    )],
);
