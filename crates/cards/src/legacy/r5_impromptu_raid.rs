//! Impromptu Raid as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::IMPROMPTU_RAID,
    oracle_id = "f46fe37f-c552-44e6-9657-ff63dbbd0ccf",
    scryfall_id = "f2171e1c-fd36-43a6-ade3-c3aba8915139",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Impromptu Raid",
        mana_cost = mana!("{3}{R/G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[activated!(
        cost!("{2}{R/G}"),
        &[Effect::CaptureAffected {
            first: &[Effect::RevealTopAndSort {
                filter: &Filter::CREATURE,
                matched: SearchDest::Battlefield,
                otherwise: SearchDest::Graveyard
            }],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[
                    Effect::ModifyEvent {
                        modifier: Modifier::AddKeyword(KeywordSet::HASTE),
                        duration: Duration::Indefinitely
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
                        remember: TriggerRemember::EventObject,
                        effects: &[Effect::SacrificeEvent]
                    }
                ]
            }]
        }]
    ),],
);
