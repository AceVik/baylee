//! Charred Graverobber as rules revision 8 holds it: The printed escape cost is
//! short one black mana. Fixed in revision 9 (`COMPAT(rules_revision 9)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::Or(&[
    Filter::HasSubtype(subtypes::creature::ASSASSIN),
    Filter::HasSubtype(subtypes::creature::MERCENARY),
    Filter::HasSubtype(subtypes::creature::PIRATE),
    Filter::HasSubtype(subtypes::creature::ROGUE),
    Filter::HasSubtype(subtypes::creature::WARLOCK),
]);

card!(
    index = index::CHARRED_GRAVEROBBER,
    oracle_id = "960cff3b-678c-404e-a643-ac5e91e6b50c",
    scryfall_id = "7bbebce1-88d1-4002-8c28-746b0976d662",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Charred Graverobber",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SKELETON, subtypes::creature::MERCENARY],
        power = Some(3),
        toughness = Some(1),
        enter_modifiers = &[EnterModifier::WithCountersIf {
            kind: CounterKind::P1P1,
            count: Amount::Fixed(1),
            condition: Condition::Escaped
        }],
        escape = Some(Escape {
            cost: mana!("{3}{B}"),
            exile: 4
        }),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::GraveyardToHand {
            target: TargetSpec::CardInGraveyard(&TARGET1, PlayerRel::You)
        }],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &TARGET1,
            PlayerRel::You
        )))
    ),],
);
