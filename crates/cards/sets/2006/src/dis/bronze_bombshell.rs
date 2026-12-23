//! Bronze Bombshell — {4} — Artifact Creature — Construct
//! Oracle: When a player other than this creature's owner controls it, that player sacrifices it. If the player does, this creature deals 7 damage to the player.
//! Set: DIS #160 — Dissension | Scryfall ID: 0f2ec20d-b862-4f13-989c-aa88efa51cdf | Oracle ID: 45754ecb-1da7-4d03-b98f-7c13dc2d4119
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static STOLEN: Condition = Condition::SourceMatches(&Filter::Not(&Filter::OwnedByYou));

card!(
    index = index::BRONZE_BOMBSHELL,
    oracle_id = "45754ecb-1da7-4d03-b98f-7c13dc2d4119",
    scryfall_id = "0f2ec20d-b862-4f13-989c-aa88efa51cdf",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bronze Bombshell",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::CONSTRUCT],
        power = Some(4),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::State(&STOLEN),
        &[Effect::SacrificeSelfThen {
            then: &[Effect::DealDamage {
                amount: Amount::Fixed(7),
                target: TargetSpec::Player(PlayerRel::You)
            }]
        }]
    ),],
);
