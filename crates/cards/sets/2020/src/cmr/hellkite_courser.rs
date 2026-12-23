//! Hellkite Courser — {4}{R}{R} — Creature — Dragon
//! Oracle: Flying
//! Oracle: When this creature enters, you may put a commander you own from the command zone onto the battlefield. It gains haste. Return it to the command zone at the beginning of the next end step.
//! Set: TDC #218 — Tarkir: Dragonstorm Commander | Scryfall ID: d33eca2e-fef0-42fd-9970-46d5bdb4bd4b | Oracle ID: c5abd58f-3e00-447b-a978-64cb88ad501b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HELLKITE_COURSER,
    oracle_id = "c5abd58f-3e00-447b-a978-64cb88ad501b",
    scryfall_id = "d33eca2e-fef0-42fd-9970-46d5bdb4bd4b",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::FLYING,
    faces = &[face!(
        name = "Hellkite Courser",
        mana_cost = mana!("{4}{R}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::DRAGON],
        power = Some(6),
        toughness = Some(5),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Command(PlayerRel::You),
            filter: &Filter::And(&[Filter::IsCommander, Filter::OwnedByYou]),
            min: 0,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::Battlefield { tapped: false },
            not_chosen_movement: ChooseMove::None,
            then: &[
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
                    effects: &[Effect::ToCommandZone {
                        cards: DefinedObjects::Spec(TargetSpec::EventObject)
                    }]
                }
            ],
            for_unchosen: &[]
        }]
    ),],
);
