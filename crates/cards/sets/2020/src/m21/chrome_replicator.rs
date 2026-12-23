//! Chrome Replicator — {5} — Artifact Creature — Construct
//! Oracle: When this creature enters, if you control two or more nonland, nontoken permanents with the same name as one another, create a 4/4 colorless Construct artifact creature token.
//! Set: M21 #229 — Core Set 2021 | Scryfall ID: 1e01bcb4-e823-4da5-b433-e75be3356367 | Oracle ID: f379fa0b-e9fc-4307-a574-a0c95e5e7f72
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NONTOKEN_NONLAND: Filter = Filter::And(&[Filter::NONLAND, Filter::Not(&Filter::IsToken)]);

card!(
    index = index::CHROME_REPLICATOR,
    oracle_id = "f379fa0b-e9fc-4307-a574-a0c95e5e7f72",
    scryfall_id = "1e01bcb4-e823-4da5-b433-e75be3356367",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Chrome Replicator",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::CONSTRUCT],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::CreateToken {
            token: &generated_tokens::CONSTRUCT_ARTIFACT_4_4
        }],
        condition = Some(Condition::ControlSameNamed(&NONTOKEN_NONLAND, 2))
    ),],
);
