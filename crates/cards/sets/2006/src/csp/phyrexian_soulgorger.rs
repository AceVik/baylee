//! Phyrexian Soulgorger — {3} — Snow Artifact Creature — Phyrexian Construct
//! Oracle: Cumulative upkeep—Sacrifice a creature. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Set: CSP #141 — Coldsnap | Scryfall ID: 9d4325ea-2e84-4871-a8d6-a42b1d3d6765 | Oracle ID: b6e36e77-0cea-4b7a-b968-774b1e74a992
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const ENOUGH_CREATURES: Condition = Condition::AmountCompare {
    left: &Amount::CountOf {
        filter: &Filter::YOUR_CREATURE,
        zone: ZoneSel::Battlefield,
    },
    op: AmountCmp::AtLeast,
    right: &Amount::CountersOnSource(counters::AGE),
};

card!(
    index = index::PHYREXIAN_SOULGORGER,
    oracle_id = "b6e36e77-0cea-4b7a-b968-774b1e74a992",
    scryfall_id = "9d4325ea-2e84-4871-a8d6-a42b1d3d6765",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Phyrexian Soulgorger",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        supertypes = SupertypeSet::SNOW,
        subtypes = &[subtypes::creature::PHYREXIAN, subtypes::creature::CONSTRUCT],
        power = Some(8),
        toughness = Some(8),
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
                    condition: ENOUGH_CREATURES,
                    then: &[Effect::ChooseOne {
                        choices: &[
                            Effect::SacrificeAmountForPlayers {
                                who: PlayerRel::You,
                                filter: &Filter::CREATURE,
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
    ],
);
