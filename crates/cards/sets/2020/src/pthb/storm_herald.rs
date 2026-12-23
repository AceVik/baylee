//! Storm Herald — {2}{R} — Creature — Human Shaman
//! Oracle: Haste
//! Oracle: When this creature enters, return any number of Aura cards from your graveyard to the battlefield attached to creatures you control. Exile those Auras at the beginning of your next end step. If those Auras would leave the battlefield, exile them instead of putting them anywhere else.
//! Set: THB #156 — Theros Beyond Death | Scryfall ID: e0594aa2-1c53-4271-a0d0-9002c07f3697 | Oracle ID: 1692602a-0c44-485c-aadc-c9c70ed70ea8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::STORM_HERALD,
    oracle_id = "1692602a-0c44-485c-aadc-c9c70ed70ea8",
    scryfall_id = "e0594aa2-1c53-4271-a0d0-9002c07f3697",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    keywords = KeywordSet::HASTE,
    faces = &[face!(
        name = "Storm Herald",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SHAMAN],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[
        // An Aura that can enchant no creature of yours stays in the graveyard
        // (CR 303.4i). Each one that came is exiled by its own ability at the end step
        // and by a replacement whenever it would leave before.
        triggered!(
            Trigger::ETB,
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Graveyard(PlayerRel::You),
                    filter: &Filter::HasSubtype(subtypes::enchantment::AURA),
                    min: 0,
                    max: Amount::Fixed(99),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }],
                then: &[
                    Effect::PutOntoBattlefieldAttached {
                        subject: DefinedObjects::Remembered,
                        host: AttachHost::ChosenPermanent(&Filter::YOUR_CREATURE),
                        owner_control: false,
                        tapped: false
                    },
                    Effect::RepeatEachObject {
                        zone: ZoneSel::Battlefield,
                        filter: &Filter::Any,
                        only_found: true,
                        then: &[
                            Effect::AddTempModifier {
                                target: TargetSpec::EventObject,
                                modifier: Modifier::ExileInsteadOfLeavingBattlefield,
                                duration: Duration::Indefinitely
                            },
                            Effect::RegisterDelayedTrigger {
                                when: DelayedTriggerWhen::AtStep {
                                    step: DelayedStep::EndStep,
                                    whose: Some(PlayerRel::You),
                                    this_turn_only: false,
                                    recurring: false
                                },
                                condition: None,
                                targets: None,
                                remember: TriggerRemember::EventObject,
                                effects: &[Effect::Exile {
                                    target: TargetSpec::EventObject
                                }]
                            }
                        ]
                    }
                ]
            }]
        ),
    ],
);
