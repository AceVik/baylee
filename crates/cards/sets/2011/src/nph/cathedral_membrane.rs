//! Cathedral Membrane — {1}{W/P} — Artifact Creature — Phyrexian Wall
//! Oracle: ({W/P} can be paid with either {W} or 2 life.)
//! Oracle: Defender
//! Oracle: When this creature dies during combat, it deals 6 damage to each creature it blocked this combat.
//! Set: NPH #5 — New Phyrexia | Scryfall ID: 07592731-68be-4218-bb2c-c2523c5a27f1 | Oracle ID: 0297eeb2-47ec-4f9a-b1ad-4e7286994f00
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKED_BY_IT: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Did(Deed::WasBlockedBySource, Since::ThisCombat),
]);

card!(
    index = index::CATHEDRAL_MEMBRANE,
    oracle_id = "0297eeb2-47ec-4f9a-b1ad-4e7286994f00",
    scryfall_id = "07592731-68be-4218-bb2c-c2523c5a27f1",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::DEFENDER,
    faces = &[face!(
        name = "Cathedral Membrane",
        mana_cost = mana!("{1}{W/P}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::WALL],
        power = Some(0),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::Dies(&Filter::This),
        &[Effect::DealDamageEach {
            amount: Amount::Fixed(6),
            filter: &BLOCKED_BY_IT
        }],
        condition = Some(Condition::DuringCombat)
    ),],
);
