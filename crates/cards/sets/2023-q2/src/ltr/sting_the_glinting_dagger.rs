//! Sting, the Glinting Dagger — {2} — Legendary Artifact — Equipment
//! Oracle: Equipped creature gets +1/+1 and has haste.
//! Oracle: At the beginning of each combat, untap equipped creature.
//! Oracle: Equipped creature has first strike as long as it's blocking or blocked by a Goblin or Orc.
//! Oracle: Equip {2}
//! Set: LTR #250 — The Lord of the Rings: Tales of Middle-earth | Scryfall ID: afbec7e7-f5b9-407e-bf96-2e088710e791 | Oracle ID: 973c49a1-8425-40b9-8bdc-2c2434222314
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GOBLIN_OR_ORC: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Or(&[
        Filter::HasSubtype(subtypes::creature::GOBLIN),
        Filter::HasSubtype(subtypes::creature::ORC),
    ]),
]);

card!(
    index = index::STING_THE_GLINTING_DAGGER,
    oracle_id = "973c49a1-8425-40b9-8bdc-2c2434222314",
    scryfall_id = "afbec7e7-f5b9-407e-bf96-2e088710e791",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sting, the Glinting Dagger",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{2}")),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::ModifyPT(1, 1)
        ),
        static_ability!(
            Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
            Modifier::AddKeyword(KeywordSet::HASTE)
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::AttachedToBySource,
                Filter::Is(Trait::InCombatWith(&GOBLIN_OR_ORC)),
            ]),
            Modifier::AddKeyword(KeywordSet::FIRST_STRIKE)
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::UntapAll {
                filter: &Filter::AttachedToBySource
            }]
        ),
    ],
);
