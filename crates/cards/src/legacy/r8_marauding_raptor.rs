//! Marauding Raptor before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter =
    Filter::And(&[Filter::CREATURE, Filter::Another, Filter::ControlledByYou]);

static REM_COND2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::DINOSAUR),
]);

card!(
    index = index::MARAUDING_RAPTOR,
    oracle_id = "b3fe2f61-c58e-4ebc-a5e3-99d6b6f62caf",
    scryfall_id = "0b5cf2aa-f6dd-47d2-a57f-0ae2308c0f9a",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Marauding Raptor",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DINOSAUR],
        power = Some(2),
        toughness = Some(3),
    ),],
    abilities = &[
        static_ability!(Filter::YOUR_CREATURE, Modifier::SpellsCostLess(1)),
        triggered!(
            Trigger::EntersBattlefield(&TRIGGER1),
            &[Effect::CaptureAffected {
                first: &[Effect::DealDamage {
                    amount: Amount::Fixed(2),
                    target: TargetSpec::EventObject
                }],
                then: &[Effect::ForEachRemembered {
                    filter: &REM_COND2,
                    effects: &[Effect::PumpFilter {
                        filter: &Filter::This,
                        controlled_by: None,
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::EMPTY,
                        duration: Duration::UntilEndOfTurn
                    }]
                }]
            }]
        ),
    ],
);
