//! Sword of the Paruns — {4} — Artifact — Equipment
//! Oracle: As long as equipped creature is tapped, tapped creatures you control get +2/+0.
//! Oracle: As long as equipped creature is untapped, untapped creatures you control get +0/+2.
//! Oracle: {3}: You may tap or untap equipped creature.
//! Oracle: Equip {3}
//! Set: RVR #270 — Ravnica Remastered | Scryfall ID: 3e0fd1d6-c57e-47c7-a87f-0487cf5b2786 | Oracle ID: cc33444e-da8c-4af5-b3ed-552e91b0e656
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_TAPPED: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::Tapped]);
static YOUR_UNTAPPED: Filter = Filter::And(&[Filter::YOUR_CREATURE, Filter::Not(&Filter::Tapped)]);

card!(
    index = index::SWORD_OF_THE_PARUNS,
    oracle_id = "cc33444e-da8c-4af5-b3ed-552e91b0e656",
    scryfall_id = "3e0fd1d6-c57e-47c7-a87f-0487cf5b2786",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sword of the Paruns",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        static_ability!(
            YOUR_TAPPED,
            Modifier::ModifyPT(2, 0),
            condition = Some(Condition::AttachedMatches(&Filter::Tapped))
        ),
        static_ability!(
            YOUR_UNTAPPED,
            Modifier::ModifyPT(0, 2),
            condition = Some(Condition::AttachedMatches(&Filter::Not(&Filter::Tapped)))
        ),
        activated!(
            cost!("{3}"),
            &[Effect::MayDo {
                effects: &[Effect::ToggleTapAll {
                    filter: &Filter::AttachedToBySource
                }]
            }]
        ),
        equip!(cost!("{3}")),
    ],
);
