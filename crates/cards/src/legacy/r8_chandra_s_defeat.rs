//! Chandra's Defeat before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TARGET1: Filter = Filter::Or(&[
    Filter::And(&[
        Filter::CREATURE,
        Filter::HasColor(ColorSet::from_slice(&[Color::Red])),
    ]),
    Filter::And(&[
        Filter::PLANESWALKER,
        Filter::HasColor(ColorSet::from_slice(&[Color::Red])),
    ]),
]);

static COND2: Filter = Filter::And(&[
    Filter::PLANESWALKER,
    Filter::HasSubtype(subtypes::planeswalker::CHANDRA),
]);

card!(
    index = index::CHANDRA_S_DEFEAT,
    oracle_id = "a57ad23b-cff3-45e5-98b3-1b20224aaa19",
    scryfall_id = "f38c6613-b1f7-4b38-b956-7860d041e593",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Chandra's Defeat",
        mana_cost = mana!("{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::DealDamage {
                amount: Amount::Fixed(5),
                target: TargetSpec::Object(&TARGET1)
            },
            Effect::PlayerMayPayCostThen {
                player: PlayerRel::You,
                cost: &CostPart::Discard(&Filter::Any),
                effect: &Effect::IfCondition {
                    condition: Condition::ObjectMatches {
                        what: &TargetSpec::Object(&Filter::Any),
                        filter: &COND2
                    },
                    then: &[Effect::draw(1)],
                    otherwise: &[]
                }
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&TARGET1)))
    ),],
);
