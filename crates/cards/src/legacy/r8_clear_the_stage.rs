//! Clear the Stage before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

static CHECK1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::ControlledByYou,
    Filter::PowerAtLeast(4),
]);

card!(
    index = index::CLEAR_THE_STAGE,
    oracle_id = "77b6a3db-c098-4b06-bc7f-136eef892d30",
    scryfall_id = "0ac65975-6ff5-4863-b7b7-d7dbea213b50",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Clear the Stage",
        mana_cost = mana!("{4}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::NegXFixed(3),
                toughness: Amount::NegXFixed(3),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::WithSecondTarget(&[Effect::IfCondition {
                condition: Condition::ControlCount(&CHECK1, 1),
                then: &[Effect::GraveyardToHand {
                    target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You)
                }],
                otherwise: &[]
            }])
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE))),
        second_targets = Some(TargetReq::up_to_one(TargetSpec::CardInGraveyard(
            &Filter::CREATURE,
            PlayerRel::You
        )))
    ),],
);
