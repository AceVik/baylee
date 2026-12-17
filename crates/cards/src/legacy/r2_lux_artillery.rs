//! Lux Artillery as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;

static TRIGGER1: Filter =
    Filter::And(&[Filter::ARTIFACT, Filter::CREATURE, Filter::ControlledByYou]);

card!(
    index = index::LUX_ARTILLERY,
    oracle_id = "cbd76b22-d04e-48e7-bcab-c7f5466d67d8",
    scryfall_id = "a3c9579b-e3e7-4dc7-a775-b7c8d2758f24",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Lux Artillery",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(
            Trigger::SpellCast(&TRIGGER1),
            &[Effect::ModifyEvent {
                modifier: Modifier::GrantSunburst,
                duration: Duration::Indefinitely
            }]
        ),
        triggered!(
            Trigger::StepBegin {
                step: StepKind::End,
                whose: PlayerRel::You
            },
            &[Effect::DealDamage {
                amount: Amount::Fixed(10),
                target: TargetSpec::Player(PlayerRel::Opponent)
            }],
            condition = Some(Condition::AmountAtLeast(
                Amount::TotalCountersAmong {
                    filter: &Filter::ARTIFACT_OR_CREATURE,
                    controller: Some(PlayerRel::You),
                    kind: None,
                    exclude_source: false
                },
                30
            ))
        ),
    ],
);
