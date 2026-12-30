//! House Cartographer as rules revision 8 holds it: Survival required the
//! tapped creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

card!(
    index = index::HOUSE_CARTOGRAPHER,
    oracle_id = "76d93d50-4fc1-4ed4-a6dc-5fb193286b54",
    scryfall_id = "2a534918-a009-4f7d-87c9-5ef600b6e7c2",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "House Cartographer",
        mana_cost = mana!("{1}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::SCOUT,
            subtypes::creature::SURVIVOR
        ],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::SecondMain,
            whose: PlayerRel::You
        },
        &[Effect::RevealUntil {
            filter: &Filter::LAND,
            found: SearchDest::Hand
        }],
        condition = Some(Condition::SourceMatches(&CHECK1))
    ),],
);
