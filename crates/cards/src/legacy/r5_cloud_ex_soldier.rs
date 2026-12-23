//! Cloud, Ex-SOLDIER as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::artifact::EQUIPMENT),
    Filter::ControlledByYou,
]);

static COUNT2: Filter = Filter::And(&[Filter::CREATURE, Filter::Attacking, Filter::Equipped]);

static COND3: Filter = Filter::And(&[Filter::CREATURE, Filter::PowerAtLeast(7)]);

card!(
    index = index::CLOUD_EX_SOLDIER,
    oracle_id = "653f0452-5802-4639-86c2-1500c3964fcb",
    scryfall_id = "07b4e4f8-6a31-4533-be51-668ce3ddc84f",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::HASTE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Cloud, Ex-SOLDIER",
        mana_cost = mana!("{2}{R}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::HUMAN,
            subtypes::creature::SOLDIER,
            subtypes::creature::MERCENARY
        ],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::AttachSlot {
                object: TargetSlot::First,
                to: TargetSlot::This,
                optional: false
            }],
            targets = Some(TargetReq::up_to_one(TargetSpec::Object(&TARGET1)))
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                Effect::DrawCards {
                    amount: Amount::CountOf {
                        filter: &COUNT2,
                        zone: ZoneSel::Battlefield
                    }
                },
                Effect::IfCondition {
                    condition: Condition::ObjectMatches {
                        what: &TargetSpec::ThisObject,
                        filter: &COND3
                    },
                    then: &[Effect::CreateTokenN {
                        token: &generated_tokens::TREASURE,
                        amount: Amount::Fixed(2)
                    }],
                    otherwise: &[]
                }
            ]
        ),
    ],
);
