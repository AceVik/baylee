//! Through the Breach as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static SPLICE1: Filter = Filter::HasSubtype(subtypes::spell::ARCANE);

card!(
    index = index::THROUGH_THE_BREACH,
    oracle_id = "c207aaee-0b67-4520-ad02-2c289228be2a",
    scryfall_id = "c90a3430-f6d9-4432-84d3-9952d2b82003",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    keywords = KeywordSet::SPLICE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Through the Breach",
        mana_cost = mana!("{4}{R}"),
        types = TypeSet::INSTANT,
        subtypes = &[subtypes::spell::ARCANE],
    ),],
    abilities = &[
        AbilityDef::splice_mana(&SPLICE1, mana!("{2}{R}{R}")),
        spell!(&[Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Hand(PlayerRel::You),
            filter: &Filter::CREATURE,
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
                    effects: &[Effect::SacrificeEvent]
                }
            ],
            for_unchosen: &[]
        }]),
    ],
);
