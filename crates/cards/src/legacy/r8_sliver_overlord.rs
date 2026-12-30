//! Sliver Overlord before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SEARCH1: Filter = Filter::HasSubtype(subtypes::creature::SLIVER);

static TARGET2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::SLIVER),
]);

card!(
    index = index::SLIVER_OVERLORD,
    oracle_id = "762d864b-69bc-43ac-af2f-e18186010169",
    scryfall_id = "3c16915b-c50d-4fb5-830f-9ca4597a9c0f",
    color_identity = ColorSet::from_slice(&[
        Color::Black,
        Color::Green,
        Color::Red,
        Color::Blue,
        Color::White
    ]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sliver Overlord",
        mana_cost = mana!("{W}{U}{B}{R}{G}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::SLIVER, subtypes::creature::MUTANT],
        power = Some(7),
        toughness = Some(7),
    ),],
    abilities = &[
        activated!(
            cost!("{3}"),
            &[Effect::SearchLibrary {
                filter: &SEARCH1,
                finds: &[Find::HAND],
                optional: false
            }]
        ),
        activated!(
            cost!("{3}"),
            &[Effect::continuous(
                &Filter::This,
                Modifier::GainControl,
                Duration::Indefinitely
            )],
            target = Some(TargetSpec::Object(&TARGET2))
        ),
    ],
);
