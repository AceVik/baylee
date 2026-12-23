//! Mirkwood Trapper as rules revision 2 holds it: the definition the reader
//! wrote before reader rules this file had not been regenerated through, until
//! the full run of 17.12.2026. Fixed in revision 3
//! (`COMPAT(rules_revision 3)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[Filter::CREATURE, Filter::AttackingYou]);

static CHECK2: Filter = Filter::And(&[Filter::CREATURE, Filter::AttackingYou]);

card!(
    index = index::MIRKWOOD_TRAPPER,
    oracle_id = "debbbdb2-2fa8-413f-b394-977212915c65",
    scryfall_id = "ca079e59-4433-49c7-9001-abac20b776e4",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Mirkwood Trapper",
        mana_cost = mana!("{1}{G}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ELF, subtypes::creature::SCOUT],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::OneOrMoreAttack(&TRIGGER1),
            &[Effect::PumpTarget {
                power: Amount::NegXFixed(2),
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(
                &Filter::ATTACKING_CREATURE
            )))
        ),
        triggered!(
            Trigger::OneOrMoreAttack(&Filter::CREATURE),
            &[Effect::ChooseCard {
                chooser: PlayerRel::EventPlayer,
                zone: ChooseZone::Battlefield,
                filter: &Filter::ATTACKING_CREATURE,
                min: 0,
                max: Amount::Fixed(1),
                movement: ChooseMove::None,
                then: &[Effect::PumpEventObject {
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(0),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                }]
            }],
            condition = Some(Condition::BattlefieldCountAtMost(&CHECK2, 0))
        ),
    ],
);
