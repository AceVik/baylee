//! Ilharg, the Raze-Boar — {3}{R}{R} — Legendary Creature — Boar God
//! Oracle: Trample
//! Oracle: Whenever Ilharg attacks, you may put a creature card from your hand onto the battlefield tapped and attacking. Return that creature to your hand at the beginning of the next end step.
//! Oracle: When Ilharg dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.
//! Set: RVR #113 — Ravnica Remastered | Scryfall ID: 3d397fc3-fd4e-45ad-ad40-0f8a585c15fd | Oracle ID: 8d571129-9030-47e0-9624-a49fb63e5a1b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::ILHARG_THE_RAZE_BOAR,
    oracle_id = "8d571129-9030-47e0-9624-a49fb63e5a1b",
    scryfall_id = "3d397fc3-fd4e-45ad-ad40-0f8a585c15fd",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::TRAMPLE,
    faces = &[face!(
        name = "Ilharg, the Raze-Boar",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::BOAR, subtypes::creature::GOD],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Hand(PlayerRel::You),
                filter: &Filter::CREATURE,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[
                    Effect::PutOntoBattlefieldAttacking {
                        subject: DefinedObjects::Found,
                        owner_control: false,
                        tapped: true
                    },
                    Effect::RepeatEachObject {
                        zone: ZoneSel::Battlefield,
                        filter: &Filter::Any,
                        only_found: true,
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
                            effects: &[Effect::ReturnToHand {
                                target: TargetSpec::EventObject
                            }]
                        }]
                    }
                ],
                for_unchosen: &[]
            }]
        ),
        triggered!(
            Trigger::DiesOrExiled(&Filter::This),
            &[Effect::MayDo {
                effects: &[Effect::PutInLibrary {
                    card: TargetSpec::EventObject,
                    departed: true,
                    place: LibraryPlace::Beneath(2)
                }]
            }]
        ),
    ],
);
