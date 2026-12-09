//! Dorothea, Vengeful Victim // Dorothea's Retribution as rules revision 0 plays it.
//! The token it makes is sacrificed at the delayed time by whoever controls
//! it then (fixed in revision 1: only by the ability's controller, while
//! they control it, CR 701.21a). A verbatim copy of the definition from
//! before the fix, so a record from before it replays with the hashes it
//! holds. Never edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GRANTED_TRIGGER_1: AbilityDef = triggered!(
    Trigger::Attacks(&Filter::This),
    &[
        Effect::CreateTokenAttacking {
            token: &generated_tokens::SPIRIT_4_4_WHITE_FLYING,
            amount: Amount::Fixed(1),
            sacrifice_at_next_end_step: false
        },
        Effect::RegisterDelayedTrigger {
            when: DelayedTriggerWhen::AtStep {
                step: DelayedStep::CombatEnd,
                whose: None,
                this_turn_only: true,
                recurring: false
            },
            condition: None,
            targets: None,
            remember: TriggerRemember::EachCreatedToken,
            effects: &[Effect::SacrificeEvent]
        }
    ]
);

card!(
    index = index::DOROTHEA_VENGEFUL_VICTIM,
    oracle_id = "2cef4171-8151-4ee9-83a7-bcb5116451bf",
    scryfall_id = "8c927707-abb5-4a9d-ac53-25df182d6e9b",
    color_identity = ColorSet::from_slice(&[Color::Blue, Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[
        face!(
            name = "Dorothea, Vengeful Victim",
            mana_cost = mana!("{W}{U}"),
            types = TypeSet::CREATURE,
            supertypes = SupertypeSet::LEGENDARY,
            subtypes = &[subtypes::creature::SPIRIT],
            power = Some(4),
            toughness = Some(4),
            keywords = KeywordSet::FLYING,
            abilities = &[
                triggered!(
                    Trigger::Attacks(&Filter::This),
                    &[Effect::AtEndOfCombat {
                        about: TargetSpec::EventObject,
                        effects: &[Effect::SacrificeSelf]
                    }]
                ),
                triggered!(
                    Trigger::Blocks(&Filter::This),
                    &[Effect::AtEndOfCombat {
                        about: TargetSpec::EventObject,
                        effects: &[Effect::SacrificeSelf]
                    }]
                ),
            ],
        ),
        face!(
            name = "Dorothea's Retribution",
            mana_cost = mana!("{1}{W}{U}"),
            types = TypeSet::ENCHANTMENT,
            subtypes = &[subtypes::enchantment::AURA],
            color_indicator = ColorSet::from_slice(&[Color::Blue, Color::White]),
            disturb = true,
            abilities = &[
                spell!(
                    &[Effect::AttachSelf {
                        target: TargetSpec::Object(&Filter::CREATURE)
                    }],
                    targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
                ),
                static_ability!(
                    Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]),
                    Modifier::GrantTriggeredDefinition(&GRANTED_TRIGGER_1)
                ),
                AbilityDef::Replacement(ReplacementRule::ExileSelfInsteadOfGraveyard),
            ],
            castable_from_hand = false,
        ),
    ],
);
