//! Tears of Rage — {2}{R}{R} — Instant
//! Oracle: Cast this spell only during the declare attackers step.
//! Oracle: Attacking creatures you control get +X/+0 until end of turn, where X is the number of attacking creatures. Sacrifice those creatures at the beginning of the next end step.
//! Set: DST #70 — Darksteel | Scryfall ID: 070fa2d9-6238-49f6-9d63-75ae88ced8e5 | Oracle ID: 564ffd21-bffb-488d-a496-cca29f344cdc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static YOUR_ATTACKERS: Filter = Filter::And(&[Filter::ATTACKING_CREATURE, Filter::ControlledByYou]);
static YOUR_REMEMBERED: Filter = Filter::And(&[Filter::IsRemembered, Filter::ControlledByYou]);

card!(
    index = index::TEARS_OF_RAGE,
    oracle_id = "564ffd21-bffb-488d-a496-cca29f344cdc",
    scryfall_id = "070fa2d9-6238-49f6-9d63-75ae88ced8e5",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Tears of Rage",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[
            Effect::PumpFilter {
                filter: &YOUR_ATTACKERS,
                controlled_by: None,
                power: Amount::CountOf {
                    filter: &Filter::ATTACKING_CREATURE,
                    zone: ZoneSel::Battlefield
                },
                toughness: Amount::Fixed(0),
                keywords: KeywordSet::EMPTY,
                duration: Duration::UntilEndOfTurn
            },
            Effect::RegisterDelayedTrigger {
                when: DelayedTriggerWhen::AtStep {
                    step: DelayedStep::EndStep,
                    whose: None,
                    this_turn_only: false,
                    recurring: false
                },
                condition: None,
                targets: None,
                remember: TriggerRemember::AllMatching(&YOUR_ATTACKERS),
                effects: &[Effect::SacrificeAll {
                    filter: &YOUR_REMEMBERED
                }]
            },
        ],
        condition = Some(Condition::DuringStep(StepKind::DeclareAttackers))
    )],
);
