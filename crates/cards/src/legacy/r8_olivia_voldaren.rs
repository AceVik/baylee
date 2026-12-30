//! Olivia Voldaren before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::VAMPIRE),
]);

card!(
    index = index::OLIVIA_VOLDAREN,
    oracle_id = "dd27d0f2-fe1e-4b63-9ba0-6264ca3c70f8",
    scryfall_id = "561d616c-df11-4144-acec-f9fe47efa5c7",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Olivia Voldaren",
        mana_cost = mana!("{2}{B}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::VAMPIRE],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        activated!(
            cost!("{1}{R}"),
            &[
                Effect::DealDamage {
                    amount: Amount::Fixed(1),
                    target: TargetSpec::Object(&Filter::ANOTHER_CREATURE)
                },
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::VAMPIRE),
                    Duration::Indefinitely
                ),
                Effect::AddCounterSource {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                }
            ],
            target = Some(TargetSpec::Object(&Filter::ANOTHER_CREATURE))
        ),
        activated!(
            cost!("{3}{B}{B}"),
            &[Effect::continuous(
                &Filter::This,
                Modifier::GainControl,
                Duration::WhileYouControlSource
            )],
            target = Some(TargetSpec::Object(&TARGET1))
        ),
    ],
);
