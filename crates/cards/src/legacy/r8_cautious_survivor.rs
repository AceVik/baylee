//! Cautious Survivor as rules revision 8 holds it: Survival required the tapped
//! creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

card!(
    index = index::CAUTIOUS_SURVIVOR,
    oracle_id = "28eb696f-a42c-4444-8139-dfd62029e020",
    scryfall_id = "ee2b4c1a-e058-4e06-bc46-e250fd9c9b54",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Cautious Survivor",
        mana_cost = mana!("{3}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::SURVIVOR],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::SecondMain,
            whose: PlayerRel::You
        },
        &[Effect::gain_life(2)],
        condition = Some(Condition::SourceMatches(&CHECK1))
    ),],
);
