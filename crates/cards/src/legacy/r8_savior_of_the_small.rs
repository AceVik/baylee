//! Savior of the Small as rules revision 8 holds it: Survival required the
//! tapped creature to remain on the battlefield. Fixed in revision 9
//! (`COMPAT(rules_revision 9)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CHECK1: Filter = Filter::And(&[Filter::InZone(ZoneRef::Battlefield), Filter::Tapped]);

static TARGET2: Filter = Filter::And(&[Filter::CREATURE, Filter::CmcAtMost(3)]);

card!(
    index = index::SAVIOR_OF_THE_SMALL,
    oracle_id = "15f2085f-d5e6-4bc6-870f-00fcaccd981b",
    scryfall_id = "e2ed31ea-c278-4e8c-afa7-6d09af399345",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Savior of the Small",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::KOR, subtypes::creature::SURVIVOR],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::SecondMain,
            whose: PlayerRel::You
        },
        &[Effect::GraveyardToHand {
            target: TargetSpec::CardInGraveyard(&TARGET2, PlayerRel::You)
        }],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &TARGET2,
            PlayerRel::You
        ))),
        condition = Some(Condition::SourceMatches(&CHECK1))
    ),],
);
