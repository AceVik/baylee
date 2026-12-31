//! Goblin Pyromancer before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUMP_ALL1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::GOBLIN),
]);

card!(
    index = index::GOBLIN_PYROMANCER,
    oracle_id = "696ee797-0c32-4bff-8c3d-02d05835b138",
    scryfall_id = "bb4815b7-fc20-44a4-ad1c-66d92993557f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Goblin Pyromancer",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::GOBLIN, subtypes::creature::WIZARD],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::PumpFilter {
                filter: &PUMP_ALL1,
                controlled_by: None,
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::EachPlayer
            },
            &[Effect::destroy_all(&Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::GOBLIN)
            ]))]
        ),
    ],
);
