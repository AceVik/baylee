//! Killer Instinct as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::KILLER_INSTINCT,
    oracle_id = "bbf90463-280a-413e-b8a3-4577dcf11e54",
    scryfall_id = "c808a8ec-895c-4777-9e11-e83ce34eddef",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Killer Instinct",
        mana_cost = mana!("{4}{R}{G}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::StepBegin {
            step: StepKind::Upkeep,
            whose: PlayerRel::You
        },
        &[Effect::CaptureAffected {
            first: &[Effect::PeekAndReveal {
                library: PlayerRel::You,
                count: Amount::Fixed(1),
                reveal_all: true,
                reveal_chosen: false,
                filter: &Filter::CREATURE,
                min_pick: u8::MAX,
                max_pick: u8::MAX,
                picked: PeekPickDest::Battlefield { tapped: false },
                rest: PeekRestDest::StayInOrder,
                if_picked: &[]
            }],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[
                    Effect::ModifyEvent {
                        modifier: Modifier::AddKeyword(KeywordSet::HASTE),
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
                        remember: TriggerRemember::EventObject,
                        effects: &[Effect::SacrificeEvent]
                    }
                ]
            }]
        }]
    ),],
);
