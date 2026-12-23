//! In Thrall to the Pit — {3}{R} — Sorcery
//! Oracle: Kicker {2}{B} (You may pay an additional {2}{B} as you cast this spell.)
//! Oracle: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. If this spell was kicked, sacrifice that creature at the beginning of the next end step.
//! Set: DMU #132 — Dominaria United | Scryfall ID: 0f33284f-bdb1-4982-8636-8f2e12896053 | Oracle ID: 5bf1c26b-12eb-4be7-b9d6-f8ad75a778aa
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::IN_THRALL_TO_THE_PIT,
    oracle_id = "5bf1c26b-12eb-4be7-b9d6-f8ad75a778aa",
    scryfall_id = "0f33284f-bdb1-4982-8636-8f2e12896053",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "In Thrall to the Pit",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::SORCERY,
        additional_costs = &[cost!("{2}{B}")],
    ),],
    abilities = &[spell!(
        &[
            Effect::GainControlEx {
                target: TargetSpec::Object(&Filter::CREATURE),
                to: PlayerRel::You,
                duration: Duration::UntilEndOfTurn,
                untap: true,
                haste_until_eot: true
            },
            Effect::IfKicked {
                then: &[Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::AtStep {
                        step: DelayedStep::EndStep,
                        whose: None,
                        this_turn_only: false,
                        recurring: false
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::FirstTarget,
                    effects: &[Effect::IfEventObjectMatches {
                        filter: &Filter::ControlledByYou,
                        then: &[Effect::SacrificeEvent]
                    }]
                }],
                otherwise: &[]
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
    ),],
);
