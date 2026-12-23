//! Next of Kin — {2}{G} — Enchantment — Aura
//! Oracle: Enchant creature
//! Oracle: When enchanted creature dies, you may put a creature card you own with lesser mana value from your hand or from the command zone onto the battlefield. If you do, return this card to the battlefield attached to that creature at the beginning of the next end step.
//! Set: NCC #62 — New Capenna Commander | Scryfall ID: 51a4414b-3cab-463f-a2b5-e49104f251da | Oracle ID: 5b079914-1302-40b5-8060-7c3e5b6e9eae
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static LESSER_KIN: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::OwnedByYou,
    Filter::CmcAtMostAmount(&Amount::EventManaValue),
    Filter::Not(&Filter::CmcEqualsAmount(&Amount::EventManaValue)),
]);

card!(
    index = index::NEXT_OF_KIN,
    oracle_id = "5b079914-1302-40b5-8060-7c3e5b6e9eae",
    scryfall_id = "51a4414b-3cab-463f-a2b5-e49104f251da",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Next of Kin",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::Dies(&Filter::AttachedToBySource),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::AnyOf(&[
                    ChooseZone::Hand(PlayerRel::You),
                    ChooseZone::Command(PlayerRel::You)
                ]),
                filter: &LESSER_KIN,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::Battlefield { tapped: false },
                not_chosen_movement: ChooseMove::None,
                then: &[Effect::RegisterDelayedTrigger {
                    when: DelayedTriggerWhen::AtStep {
                        step: DelayedStep::EndStep,
                        whose: None,
                        this_turn_only: false,
                        recurring: false
                    },
                    condition: None,
                    targets: None,
                    remember: TriggerRemember::EventObject,
                    effects: &[Effect::PutOntoBattlefieldAttached {
                        subject: DefinedObjects::Spec(TargetSpec::ThisObject),
                        host: AttachHost::Spec(TargetSpec::EventObject),
                        owner_control: false,
                        tapped: false
                    }]
                }],
                for_unchosen: &[]
            }]
        ),
    ],
);
