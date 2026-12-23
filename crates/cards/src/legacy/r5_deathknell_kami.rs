//! Deathknell Kami as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[
    Filter::HasSubtype(subtypes::creature::SPIRIT),
    Filter::CmcAtMost(1),
]);

card!(
    index = index::DEATHKNELL_KAMI,
    oracle_id = "4d324f8c-2139-4910-b3c3-731a2e820d6b",
    scryfall_id = "09535c14-ae50-4528-b9db-7eacee14e3fa",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Deathknell Kami",
        mana_cost = mana!("{1}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(0),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::MayDo {
                effects: &[Effect::GraveyardToHand {
                    target: TargetSpec::CardInGraveyard(&TARGET1, PlayerRel::You)
                }]
            }],
            targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &TARGET1,
                PlayerRel::You
            )))
        ),
        activated!(
            cost!("{2}"),
            &[
                Effect::PumpFilter {
                    filter: &Filter::This,
                    controlled_by: None,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::AtNextEndStep {
                    effects: &[Effect::SacrificeEvent]
                }
            ]
        ),
    ],
);
