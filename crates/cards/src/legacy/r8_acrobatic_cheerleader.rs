//! Acrobatic Cheerleader as rules revision 8 holds it: Survival required the
//! tapped creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

card!(
    index = index::ACROBATIC_CHEERLEADER,
    oracle_id = "d8ce3f18-26fe-47e8-be8b-0d89d7de7038",
    scryfall_id = "6f1a7590-3eee-4803-b192-d4fb771e6a86",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Acrobatic Cheerleader",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SURVIVOR],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::OnlyOnce(&Trigger::StepBegin {
            step: StepKind::SecondMain,
            whose: PlayerRel::You
        }),
        &[Effect::AddCounter {
            kind: CounterKind::Flying,
            amount: Amount::Fixed(1)
        }],
        condition = Some(Condition::SourceMatches(&CHECK1))
    ),],
);
