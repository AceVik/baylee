//! Kezzerdrix as rules revision 8 holds it: One creatureless opponent was
//! enough to trigger the damage. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::KEZZERDRIX,
    oracle_id = "1523671c-0cf4-442c-a5f8-c74ae31016e6",
    scryfall_id = "2744639b-f7fa-435b-9275-026eae1dd0b7",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::FIRST_STRIKE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Kezzerdrix",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::RABBIT, subtypes::creature::BEAST],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You,
        },
        &[Effect::DealDamage {
            target: TargetSpec::Player(PlayerRel::You),
            amount: Amount::Fixed(4),
        }],
        condition = Some(Condition::OpponentControlCountAtMost(&Filter::CREATURE, 0)),
    )],
);
