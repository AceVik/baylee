//! Blow Your House Down — {2}{R} — Sorcery
//! Oracle: Up to three target creatures can't block this turn. Destroy any of them that are Walls.
//! Set: ELD #114 — Throne of Eldraine | Scryfall ID: c04b85e7-a401-42d5-9629-8d4b8c8a46b0 | Oracle ID: a44e8d98-3bc8-42ce-b09f-a3b947d9ce53
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static ONE_OF_THEM_AND_A_WALL: Filter = Filter::And(&[
    Filter::IsRemembered,
    Filter::HasSubtype(subtypes::creature::WALL),
]);

card!(
    index = index::BLOW_YOUR_HOUSE_DOWN,
    oracle_id = "a44e8d98-3bc8-42ce-b09f-a3b947d9ce53",
    scryfall_id = "c04b85e7-a401-42d5-9629-8d4b8c8a46b0",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Blow Your House Down",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(
        &[
            Effect::ModifyTargets {
                modifier: Modifier::CantBlock(&Filter::Any),
                duration: Duration::UntilEndOfTurn
            },
            Effect::RememberTargetsThen {
                then: &[Effect::DestroyAll {
                    filter: &ONE_OF_THEM_AND_A_WALL,
                    no_regen: false
                }]
            },
        ],
        targets = Some(TargetReq::up_to(TargetSpec::Object(&Filter::CREATURE), 3))
    ),],
);
