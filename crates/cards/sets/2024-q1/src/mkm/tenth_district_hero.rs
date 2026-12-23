//! Tenth District Hero — {1}{W} — Creature — Human
//! Oracle: {1}{W}, Collect evidence 2: This creature becomes a Human Detective with base power and toughness 4/4 and gains vigilance.
//! Oracle: {2}{W}, Collect evidence 4: If this creature is a Detective, it becomes a legendary creature named Mileva, the Stalwart, it has base power and toughness 5/5, and it gains "Other creatures you control have indestructible."
//! Set: MKM #34 — Murders at Karlov Manor | Scryfall ID: 7c65a79e-f28a-4f30-95a4-1ea55fd84564 | Oracle ID: 0953772c-9374-4616-9c04-5838aaf626c9
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static A_DETECTIVE: Filter = Filter::HasSubtype(subtypes::creature::DETECTIVE);

card!(
    index = index::TENTH_DISTRICT_HERO,
    oracle_id = "0953772c-9374-4616-9c04-5838aaf626c9",
    scryfall_id = "7c65a79e-f28a-4f30-95a4-1ea55fd84564",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tenth District Hero",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        activated!(
            cost!("{1}{W}", CollectEvidence(2)),
            &[
                Effect::continuous(
                    &Filter::This,
                    Modifier::ReplaceCreatureTypes(subtypes::creature::HUMAN),
                    Duration::Indefinitely
                ),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::DETECTIVE),
                    Duration::Indefinitely
                ),
                Effect::continuous(&Filter::This, Modifier::SetPT(4, 4), Duration::Indefinitely),
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddKeyword(KeywordSet::VIGILANCE),
                    Duration::Indefinitely
                )
            ]
        ),
        activated!(
            cost!("{2}{W}", CollectEvidence(4)),
            &[Effect::IfCondition {
                condition: Condition::SourceMatches(&A_DETECTIVE),
                then: &[
                    Effect::continuous(
                        &Filter::This,
                        Modifier::AddSupertype(SupertypeSet::LEGENDARY),
                        Duration::Indefinitely
                    ),
                    Effect::continuous(
                        &Filter::This,
                        Modifier::SetName("Mileva, the Stalwart"),
                        Duration::Indefinitely
                    ),
                    Effect::continuous(
                        &Filter::This,
                        Modifier::SetPT(5, 5),
                        Duration::Indefinitely
                    ),
                    Effect::continuous(
                        &Filter::This,
                        Modifier::GrantStatic {
                            filter: &Filter::ANOTHER_CREATURE_YOU_CONTROL,
                            modifier: &Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE)
                        },
                        Duration::Indefinitely
                    )
                ],
                otherwise: &[]
            }]
        ),
    ],
);
