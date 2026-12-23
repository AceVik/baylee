//! Anzrag's Rampage — {3}{R}{R} — Sorcery
//! Oracle: Destroy all artifacts you don't control, then exile the top X cards of your library, where X is the number of artifacts that were put into graveyards from the battlefield this turn. You may put a creature card exiled this way onto the battlefield. It gains haste. Return it to your hand at the beginning of the next end step.
//! Set: MKM #111 — Murders at Karlov Manor | Scryfall ID: 9dc52b53-3e4f-4d7d-851f-86c6e0ac67b2 | Oracle ID: ce690a21-8117-420e-be00-cd6d9923a812
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NOT_YOUR_ARTIFACT: Filter =
    Filter::And(&[Filter::ARTIFACT, Filter::Not(&Filter::ControlledByYou)]);

card!(
    index = index::ANZRAG_S_RAMPAGE,
    oracle_id = "ce690a21-8117-420e-be00-cd6d9923a812",
    scryfall_id = "9dc52b53-3e4f-4d7d-851f-86c6e0ac67b2",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Anzrag's Rampage",
        mana_cost = mana!("{3}{R}{R}"),
        types = TypeSet::SORCERY,
    ),],
    abilities = &[spell!(&[
        Effect::DestroyAll {
            filter: &NOT_YOUR_ARTIFACT,
            no_regen: false
        },
        Effect::CaptureAffected {
            first: &[Effect::ExileTop {
                who: PlayerRel::You,
                count: Amount::EnteredThisTurn {
                    filter: &Filter::ARTIFACT,
                    from: Some(ZoneRef::Battlefield),
                    to: ZoneRef::Graveyard,
                    owner_or_ctrl: PlayerRel::EachPlayer,
                    exclude_source: false
                }
            }],
            then: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Remembered,
                filter: &Filter::CREATURE,
                min: 0,
                max: Amount::Fixed(1),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[
                    Effect::MoveAndModify {
                        subject: MoveSubject::Target(TargetSpec::EventObject),
                        expected_origin: Some(ZoneRef::Exile),
                        blink: false,
                        owner_control: false,
                        tapped: false,
                        face: None,
                        counters: None,
                        modifiers: &[Modifier::AddKeyword(KeywordSet::HASTE)],
                        duration: Duration::Indefinitely,
                        attach_source: false,
                        when_source_leaves: None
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
                        effects: &[Effect::ReturnToHand {
                            target: TargetSpec::EventObject
                        }]
                    }
                ],
                for_unchosen: &[]
            }]
        }
    ]),],
);
