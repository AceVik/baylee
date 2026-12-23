//! Sneak Attack as rules revision 5 holds it: "sacrifice it" was done by
//! whoever controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SNEAK_ATTACK,
    oracle_id = "e7aee670-e6ac-4b3a-b3d1-7b7013db8f3d",
    scryfall_id = "d07dc95d-82a8-4a58-8ea2-d4513bd7316d",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sneak Attack",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[activated!(
        cost!("{R}"),
        &[Effect::ChooseCardEx {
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
        }]
    ),],
);
