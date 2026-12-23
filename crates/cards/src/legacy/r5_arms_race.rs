//! Arms Race as rules revision 5 holds it: "sacrifice it" was done by whoever
//! controlled the permanent by then. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::ARMS_RACE,
    oracle_id = "e801c5bd-68e6-4a74-bed3-addd18db3b2b",
    scryfall_id = "cd83b2c3-bb06-42db-83bf-8903a126512c",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Arms Race",
        mana_cost = mana!("{3}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[activated!(
        cost!("{3}{R}"),
        &[Effect::ChooseCardEx {
            chooser: PlayerRel::You,
            zone: ChooseZone::Hand(PlayerRel::You),
            filter: &Filter::ARTIFACT,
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
