//! Endless Whispers — {2}{B}{B} — Enchantment
//! Oracle: Each creature has "When this creature dies, choose target opponent. That player puts this card from its owner's graveyard onto the battlefield under their control at the beginning of the next end step."
//! Set: 5DN #49 — Fifth Dawn | Scryfall ID: 266323da-9528-462e-a0a8-6ef2dda5f1ee | Oracle ID: 47630b28-c0bc-4911-8d76-33c6fcabf2d7
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static PASSES_ON: AbilityDef = triggered!(
    Trigger::Dies(&Filter::This),
    &[Effect::AsPlayer {
        who: PlayerRel::Chosen,
        effects: &[Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::AtStep {
                step: DelayedStep::EndStep,
                whose: None,
                this_turn_only: false,
                recurring: false
            },
            condition: None,
            targets: None,
            remember: TriggerRemember::EventObject,
            effects: &[Effect::reanimate(TargetSpec::EventObject)]
        }]
    }],
    targets = Some(TargetReq::one(TargetSpec::AnyOpponent))
);

card!(
    index = index::ENDLESS_WHISPERS,
    oracle_id = "47630b28-c0bc-4911-8d76-33c6fcabf2d7",
    scryfall_id = "266323da-9528-462e-a0a8-6ef2dda5f1ee",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Endless Whispers",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[static_ability!(
        Filter::CREATURE,
        Modifier::GrantTriggeredDefinition(&PASSES_ON)
    )],
);
