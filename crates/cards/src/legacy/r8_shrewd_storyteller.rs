//! Shrewd Storyteller as rules revision 8 holds it: Survival required the
//! tapped creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

card!(
    index = index::SHREWD_STORYTELLER,
    oracle_id = "ec238819-81f6-4904-922d-298a17cbac7e",
    scryfall_id = "f9636877-8fcc-4ad5-8eb2-a5d5ba49583d",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Shrewd Storyteller",
        mana_cost = mana!("{1}{G}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SURVIVOR],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::SecondMain,
            whose: PlayerRel::You
        },
        &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::Fixed(1)
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        condition = Some(Condition::SourceMatches(&CHECK1))
    ),],
);
