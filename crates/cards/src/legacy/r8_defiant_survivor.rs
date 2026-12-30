//! Defiant Survivor as rules revision 8 holds it: Survival required the tapped
//! creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

card!(
    index = index::DEFIANT_SURVIVOR,
    oracle_id = "7b62c53a-46a2-4c57-9eab-0c6706795b4e",
    scryfall_id = "327772f3-5a87-47af-9308-c1119ad2711d",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Defiant Survivor",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SURVIVOR],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::SecondMain,
            whose: PlayerRel::You
        },
        &[Effect::ManifestDread],
        condition = Some(Condition::SourceMatches(&CHECK1))
    ),],
);
