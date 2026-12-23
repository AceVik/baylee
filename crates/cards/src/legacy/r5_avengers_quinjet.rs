//! Avengers Quinjet as rules revision 5 holds it: it takes in objects with the
//! type that are no creatures, or creatures of a teammate. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static PUT_FROM_HAND1: Filter = Filter::HasSubtype(subtypes::creature::HERO);

static TARGET2: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::HERO),
]);

card!(
    index = index::AVENGERS_QUINJET,
    oracle_id = "905e4bd1-f5f2-4691-b13f-ce2628d26a38",
    scryfall_id = "c090d4b3-b108-4596-9d6d-738eb5e2249c",
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Avengers Quinjet",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::VEHICLE],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        crew!(3),
        modal_triggered!(
            Trigger::ETB,
            &[
                mode!(&[Effect::PutFromHandOntoBattlefield {
                    tapped: false,
                    filter: &PUT_FROM_HAND1,
                    mana_value: None,
                    optional: true
                }]),
                mode!(
                    &[Effect::GraveyardToHand {
                        target: TargetSpec::CardInGraveyard(&TARGET2, PlayerRel::You)
                    }],
                    targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                        &TARGET2,
                        PlayerRel::You
                    )))
                )
            ]
        ),
        modal_triggered!(
            Trigger::Attacks(&Filter::This),
            &[
                mode!(&[Effect::PutFromHandOntoBattlefield {
                    tapped: false,
                    filter: &PUT_FROM_HAND1,
                    mana_value: None,
                    optional: true
                }]),
                mode!(
                    &[Effect::GraveyardToHand {
                        target: TargetSpec::CardInGraveyard(&TARGET2, PlayerRel::You)
                    }],
                    targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                        &TARGET2,
                        PlayerRel::You
                    )))
                )
            ]
        ),
    ],
);
