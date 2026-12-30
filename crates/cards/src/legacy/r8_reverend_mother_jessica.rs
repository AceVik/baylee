//! Reverend Mother Jessica before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[Filter::NONCREATURE, Filter::ControlledByYou]);

static TARGET3: Filter = Filter::And(&[Filter::CREATURE, Filter::PowerAtMostSourcePower]);

card!(
    index = index::REVEREND_MOTHER_JESSICA,
    oracle_id = "eb947d87-fa06-438c-93d2-7d681468b2f1",
    scryfall_id = "9dd5c140-dbde-4d2a-b957-e832f759f073",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::PROWESS,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Reverend Mother Jessica",
        mana_cost = mana!("{2}{U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::NOBLE,
            subtypes::creature::ADVISOR
        ],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&TRIGGER1),
            &[Effect::PumpFilter {
                filter: &Filter::This,
                controlled_by: None,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }]
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::TapTarget,
                Effect::Goad {
                    target: TargetSpec::ObjectOfEachOpponent(&TARGET3)
                }
            ],
            targets = Some(TargetReq::up_to(
                TargetSpec::ObjectOfEachOpponent(&TARGET3),
                255
            ))
        ),
    ],
);
