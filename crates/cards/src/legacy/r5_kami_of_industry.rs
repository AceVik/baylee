//! Kami of Industry as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::And(&[Filter::ARTIFACT, Filter::CmcAtMost(3)]);

card!(
    index = index::KAMI_OF_INDUSTRY,
    oracle_id = "b308fa9a-3f69-4e59-9d4b-8007d9a2b1f1",
    scryfall_id = "d3d00e61-3007-43da-960b-823e9ead2acf",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kami of Industry",
        mana_cost = mana!("{4}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPIRIT],
        power = Some(3),
        toughness = Some(6),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::GraveyardToBattlefield {
                target: TargetSpec::CardInGraveyard(&TARGET1, PlayerRel::You),
                owner_control: false,
                counters: None
            },
            Effect::continuous(
                &Filter::This,
                Modifier::AddKeyword(KeywordSet::HASTE),
                Duration::Indefinitely
            ),
            Effect::AtNextEndStep {
                effects: &[Effect::SacrificeEvent]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &TARGET1,
            PlayerRel::You
        )))
    ),],
);
