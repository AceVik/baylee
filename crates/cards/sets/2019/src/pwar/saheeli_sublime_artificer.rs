//! Saheeli, Sublime Artificer — {1}{U/R}{U/R} — Legendary Planeswalker — Saheeli
//! Oracle: Whenever you cast a noncreature spell, create a 1/1 colorless Servo artifact creature token.
//! Oracle: −2: Target artifact you control becomes a copy of another target artifact or creature you control until end of turn, except it's an artifact in addition to its other types.
//! Set: CMM #935 — Commander Masters | Scryfall ID: ce35a39a-6dcd-4bbc-b43b-bd1a5425cb05 | Oracle ID: ab655810-f67e-4576-9174-35b16f5e3235
// IMPLEMENTED — transcoded from the card's rules, adopted from `xtask codegen`.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[Filter::NONCREATURE, Filter::ControlledByYou]);

static TARGET2: Filter = Filter::Or(&[
    Filter::And(&[Filter::ARTIFACT, Filter::ControlledByYou]),
    Filter::And(&[Filter::CREATURE, Filter::ControlledByYou]),
]);

card!(
    index = index::SAHEELI_SUBLIME_ARTIFICER,
    oracle_id = "ab655810-f67e-4576-9174-35b16f5e3235",
    scryfall_id = "ce35a39a-6dcd-4bbc-b43b-bd1a5425cb05",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Saheeli, Sublime Artificer",
        mana_cost = mana!("{1}{U/R}{U/R}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::SAHEELI],
        loyalty = Some(5),
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&TRIGGER1),
            &[Effect::CreateToken {
                token: &generated_tokens::SERVO_ARTIFACT_1_1
            }]
        ),
        loyalty!(
            -2,
            &[Effect::BecomeCopy {
                subject: TargetSlot::First,
                subject_filter: None,
                original: TargetSpec::ThisObject,
                original_is_second_target: true,
                until_eot: true,
                mods: &[CopyMod::AddType(TypeSet::ARTIFACT)]
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_ARTIFACT))),
            second_targets = Some(
                TargetReq::one(TargetSpec::Object(&TARGET2))
                    .with_constraint(TargetConstraint::DistinctFromPriorTargetGroups)
            )
        ),
    ],
);
