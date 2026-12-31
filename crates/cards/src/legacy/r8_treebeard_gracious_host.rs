//! Treebeard, Gracious Host before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasSubtype(subtypes::creature::HALFLING),
    ]),
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasSubtype(subtypes::creature::TREEFOLK),
    ]),
]);

card!(
    index = index::TREEBEARD_GRACIOUS_HOST,
    oracle_id = "83860749-1603-46e9-9065-e98001244193",
    scryfall_id = "cf6be41a-1acd-4668-8f13-ccd495fbc7bd",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::White]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::TRAMPLE,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Treebeard, Gracious Host",
        mana_cost = mana!("{2}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::TREEFOLK],
        power = Some(0),
        toughness = Some(5),
    ),],
    abilities = &[
        AbilityDef::Ward { mana: 2 },
        triggered!(
            Trigger::ETB,
            &[Effect::CreateTokenN {
                token: &generated_tokens::FOOD,
                amount: Amount::Fixed(2)
            }]
        ),
        triggered!(
            Trigger::GainsLife(PlayerRel::You),
            &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::EventAmount
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
        ),
    ],
);
