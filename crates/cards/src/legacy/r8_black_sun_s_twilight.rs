//! Black Sun's Twilight before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;

static GRAVE_CHOICE1: Filter = Filter::And(&[Filter::CREATURE, Filter::CmcAtMostX]);

card!(
    index = index::BLACK_SUN_S_TWILIGHT,
    oracle_id = "af105cda-1f7c-4868-9407-a97c46bd762d",
    scryfall_id = "e5bb4def-c67c-44c2-b3b2-8c53a077432d",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Black Sun's Twilight",
        mana_cost = mana!("{X}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpTarget {
                power: Amount::NegX,
                toughness: Amount::NegX,
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::IfCondition {
                condition: Condition::XAtLeast(5),
                then: &[Effect::ChooseFromYourGraveyard {
                    filter: &GRAVE_CHOICE1,
                    destination: SearchDest::Battlefield,
                    tapped: true,
                    optional: true
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::up_to_one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
