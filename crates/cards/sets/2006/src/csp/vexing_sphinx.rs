//! Vexing Sphinx — {1}{U}{U} — Creature — Sphinx
//! Oracle: Flying
//! Oracle: Cumulative upkeep—Discard a card. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Oracle: When this creature dies, draw a card for each age counter on it.
//! Set: DMR #73 — Dominaria Remastered | Scryfall ID: 2c75f806-b900-403c-8de1-cc3173afc8f0 | Oracle ID: c2affd47-2404-44b0-a571-e64e948130eb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const ENOUGH_CARDS: Condition = Condition::AmountCompare {
    left: &Amount::HandSize(PlayerRel::You),
    op: AmountCmp::AtLeast,
    right: &Amount::CountersOnSource(counters::AGE),
};

card!(
    index = index::VEXING_SPHINX,
    oracle_id = "c2affd47-2404-44b0-a571-e64e948130eb",
    scryfall_id = "2c75f806-b900-403c-8de1-cc3173afc8f0",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Vexing Sphinx",
        mana_cost = mana!("{1}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::SPHINX],
        power = Some(4),
        toughness = Some(4),
    ),],
    abilities = &[
        // The whole price is paid at once or not at all (CR 702.24a).
        triggered!(
            Trigger::StepBegin {
                step: StepKind::Upkeep,
                whose: PlayerRel::You
            },
            &[
                Effect::AddCounter {
                    kind: counters::AGE,
                    amount: Amount::Fixed(1)
                },
                Effect::IfCondition {
                    condition: ENOUGH_CARDS,
                    then: &[Effect::ChooseOne {
                        choices: &[
                            Effect::DiscardAmountForPlayers {
                                who: PlayerRel::You,
                                amount: Amount::CountersOnSource(counters::AGE)
                            },
                            Effect::SacrificeSelf
                        ]
                    }],
                    otherwise: &[Effect::SacrificeSelf]
                }
            ],
            condition = Some(Condition::SourceMatches(&Filter::InZone(
                ZoneRef::Battlefield
            )))
        ),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[Effect::DrawCards {
                amount: Amount::CountersOnSource(counters::AGE)
            }]
        ),
    ],
);
