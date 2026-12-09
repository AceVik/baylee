//! D-7 Battle Cruiser as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::D_7_BATTLE_CRUISER,
    oracle_id = "5e696f9a-425c-470a-870e-10d2ba3bb27d",
    scryfall_id = "6c22998d-7bd7-433d-95b8-50f2fd8b7b7f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "D-7 Battle Cruiser",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::SPACECRAFT],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        activated!(
            cost!(TapOther(&Filter::ANOTHER_CREATURE_YOU_CONTROL)),
            &[Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::TappedPower
            }],
            timing = ActivationTiming::SorcerySpeed
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::CombatBegin,
                whose: PlayerRel::You
            },
            &[
                Effect::CreateToken {
                    token: &generated_tokens::KLINGON_WARRIOR_2_1_RED_HASTE
                },
                Effect::AtNextEndStepForCreatedTokens {
                    effects: &[Effect::SacrificeEvent]
                }
            ],
            condition = Some(Condition::Station(3))
        ),
        static_ability!(
            Filter::This,
            Modifier::AddTypeIfCountersAtLeast {
                kind: CounterKind::Charge,
                at_least: 8,
                types: TypeSet::CREATURE
            }
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeywordIfCountersAtLeast {
                kind: CounterKind::Charge,
                at_least: 8,
                keywords: KeywordSet::FLYING
            }
        ),
    ],
);
