//! Alacrian Armory — {3}{W} — Artifact
//! Oracle: Creatures you control get +0/+1 and have vigilance.
//! Oracle: At the beginning of combat on your turn, choose up to one target Mount or Vehicle you control. Until end of turn, that permanent becomes saddled if it's a Mount and becomes an artifact creature if it's a Vehicle.
//! Set: DFT #2 — Aetherdrift | Scryfall ID: d39f7f98-ad5e-4e5e-9f7b-abe0984ffe17 | Oracle ID: 3fa2d51c-d549-4287-ac3b-76bc72bcd8bc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static MOUNT_OR_VEHICLE: Filter =
    Filter::And(&[Filter::Or(&[MOUNT, VEHICLE]), Filter::ControlledByYou]);
static MOUNT: Filter = Filter::HasSubtype(subtypes::creature::MOUNT);
static VEHICLE: Filter = Filter::HasSubtype(subtypes::artifact::VEHICLE);
static TARGET: TargetSpec = TargetSpec::Object(&MOUNT_OR_VEHICLE);

card!(
    index = index::ALACRIAN_ARMORY,
    oracle_id = "3fa2d51c-d549-4287-ac3b-76bc72bcd8bc",
    scryfall_id = "d39f7f98-ad5e-4e5e-9f7b-abe0984ffe17",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Alacrian Armory",
        mana_cost = mana!("{3}{W}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        static_ability!(Filter::YOUR_CREATURE, Modifier::ModifyPT(0, 1)),
        static_ability!(
            Filter::YOUR_CREATURE,
            Modifier::AddKeyword(KeywordSet::VIGILANCE)
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[
                Effect::IfCondition {
                    condition: Condition::ObjectMatches {
                        what: &TARGET,
                        filter: &MOUNT
                    },
                    then: &[Effect::SetState {
                        subject: StateSubject::Targets,
                        transition: StateTransition::BecomeSaddled,
                        if_cant: &[]
                    }],
                    otherwise: &[]
                },
                Effect::IfCondition {
                    condition: Condition::ObjectMatches {
                        what: &TARGET,
                        filter: &VEHICLE
                    },
                    then: &[Effect::AddTempModifier {
                        target: TARGET,
                        modifier: Modifier::AddType(TypeSet::ARTIFACT.union(TypeSet::CREATURE)),
                        duration: Duration::UntilEndOfTurn
                    }],
                    otherwise: &[]
                }
            ],
            targets = Some(TargetReq::up_to_one(TARGET))
        ),
    ],
);
