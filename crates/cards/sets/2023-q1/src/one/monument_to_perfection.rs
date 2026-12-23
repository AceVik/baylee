//! Monument to Perfection — {2} — Artifact
//! Oracle: {3}, {T}: Search your library for a basic, Sphere, or Locus land card, reveal it, put it into your hand, then shuffle.
//! Oracle: {3}: This artifact becomes a 9/9 Phyrexian Construct artifact creature, loses all abilities, and gains indestructible and toxic 9. Activate only if there are nine or more lands with different names among the basic, Sphere, and Locus lands you control.
//! Set: ONE #233 — Phyrexia: All Will Be One | Scryfall ID: ab892e7b-6797-4ede-ab5d-d9d0fa488c80 | Oracle ID: df4bb104-d939-434f-8a1c-e89beda27c90
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static NAMED: Filter = Filter::And(&[
    Filter::LAND,
    Filter::Or(&[
        Filter::HasSupertype(SupertypeSet::BASIC),
        Filter::HasSubtype(subtypes::land::SPHERE),
        Filter::HasSubtype(subtypes::land::LOCUS),
    ]),
]);

card!(
    index = index::MONUMENT_TO_PERFECTION,
    oracle_id = "df4bb104-d939-434f-8a1c-e89beda27c90",
    scryfall_id = "ab892e7b-6797-4ede-ab5d-d9d0fa488c80",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Monument to Perfection",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        activated!(
            cost!("{3}", TapSelf),
            &[Effect::SearchLibrary {
                filter: &NAMED,
                finds: &[Find::HAND],
                optional: false
            }]
        ),
        activated!(
            cost!("{3}"),
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::BecomeTypes {
                        types: TypeSet::ARTIFACT.union(TypeSet::CREATURE),
                        subtypes: &[subtypes::creature::PHYREXIAN, subtypes::creature::CONSTRUCT],
                    },
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::LoseAllAbilities,
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE),
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::GrantToxic(9),
                    Duration::Indefinitely
                ),
                Effect::continuous(&Filter::This, Modifier::SetPT(9, 9), Duration::Indefinitely),
            ],
            condition = Some(Condition::ControlDistinctNames(&NAMED, 9))
        ),
    ],
);
