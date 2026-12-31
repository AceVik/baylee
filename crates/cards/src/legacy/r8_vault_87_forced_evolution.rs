//! Vault 87: Forced Evolution before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::MUTANT)),
]);

static COND2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::HasSubtype(subtypes::creature::MUTANT),
]);

card!(
    index = index::VAULT_87_FORCED_EVOLUTION,
    oracle_id = "1eb22223-edd4-42bf-a127-e16191cbd1c1",
    scryfall_id = "33bf267b-f41c-447a-aa35-0c01aad8a489",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Vault 87: Forced Evolution",
        mana_cost = mana!("{3}{G}{U}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[Effect::continuous(
                &Filter::This,
                Modifier::GainControl,
                Duration::WhileYouControlSource
            )],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
        ),
        chapter!(
            2,
            &[
                Effect::AddCounter {
                    kind: CounterKind::P1P1,
                    amount: Amount::Fixed(1)
                },
                Effect::continuous(
                    &Filter::This,
                    Modifier::AddSubtype(subtypes::creature::MUTANT),
                    Duration::Indefinitely
                )
            ],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
        ),
        chapter!(
            3,
            &[Effect::DrawCards {
                amount: Amount::GreatestPowerAmong(&COND2)
            }]
        ),
    ],
);
