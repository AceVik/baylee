//! Junkyo Bell as rules revision 5 holds it: "sacrifice it" was done by whoever
//! controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::JUNKYO_BELL,
    oracle_id = "2935b603-d459-4f50-b244-0746febaaacd",
    scryfall_id = "7bd002c7-21ec-4f77-81be-2788fa267f21",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Junkyo Bell",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        &[Effect::MayDo {
            effects: &[
                Effect::PumpTarget {
                    power: Amount::CountOf {
                        filter: &Filter::YOUR_CREATURE,
                        zone: ZoneSel::Battlefield
                    },
                    toughness: Amount::CountOf {
                        filter: &Filter::YOUR_CREATURE,
                        zone: ZoneSel::Battlefield
                    },
                    keywords: KeywordSet::EMPTY,
                    duration: Duration::UntilEndOfTurn
                },
                Effect::AtNextEndStep {
                    effects: &[Effect::SacrificeEvent]
                }
            ]
        }],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::YOUR_CREATURE)))
    ),],
);
