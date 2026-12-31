//! Mana-Charged Dragon before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::MANA_CHARGED_DRAGON,
    oracle_id = "87354a7b-01be-419e-b383-4c28e12a2f2b",
    scryfall_id = "03245712-18b9-48d2-b95e-24a38367abb9",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::FLYING.union(KeywordSet::TRAMPLE),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Mana-Charged Dragon",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(5),
        toughness = Some(5),
    ),],
    abilities = &[
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::RepeatEach {
                    domain: RepeatDomain::EachPlayerStartingWithYou,
                    effects: &[Effect::ChooseNumberEx {
                        chooser: PlayerRel::EventPlayer,
                        min: Amount::Fixed(0),
                        max: Amount::Fixed(u32::MAX),
                        prompt: NumberChoiceKind::ManaPayment,
                        pay_cost: Some(VariablePayKind::GenericMana),
                        then: &[Effect::AccumulateChosenNumber]
                    }]
                },
                Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }
            ]
        ),
        triggered!(
            Trigger::Blocks(&Filter::This),
            &[
                Effect::RepeatEach {
                    domain: RepeatDomain::EachPlayerStartingWithYou,
                    effects: &[Effect::ChooseNumberEx {
                        chooser: PlayerRel::EventPlayer,
                        min: Amount::Fixed(0),
                        max: Amount::Fixed(u32::MAX),
                        prompt: NumberChoiceKind::ManaPayment,
                        pay_cost: Some(VariablePayKind::GenericMana),
                        then: &[Effect::AccumulateChosenNumber]
                    }]
                },
                Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }
            ]
        ),
    ],
);
