//! Summoner's Egg — {4} — Artifact Creature — Egg
//! Oracle: Imprint — When this creature enters, you may exile a card from your hand face down.
//! Oracle: When this creature dies, turn the exiled card face up. If it's a creature card, put it onto the battlefield under your control.
//! Set: 5DN #157 — Fifth Dawn | Scryfall ID: 3581ac02-5dab-423a-9cf3-275d9203f26d | Oracle ID: 2209ebd4-1131-4b8e-b0f5-aa9506dc0057
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SUMMONER_S_EGG,
    oracle_id = "2209ebd4-1131-4b8e-b0f5-aa9506dc0057",
    scryfall_id = "3581ac02-5dab-423a-9cf3-275d9203f26d",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Summoner's Egg",
        mana_cost = mana!("{4}"),
        types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
        subtypes = &[subtypes::creature::EGG],
        power = Some(0),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Hand(PlayerRel::You),
                    filter: &Filter::Any,
                    min: 0,
                    max: Amount::Fixed(1),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }],
                then: &[Effect::ExileFaceDown {
                    cards: HiddenCards::Defined(DefinedObjects::Remembered),
                    seen_by: HiddenSight::Nobody
                }]
            }]
        ),
        triggered!(
            Trigger::Dies(&Filter::This),
            &[
                Effect::SetState {
                    subject: StateSubject::LinkedExile,
                    transition: StateTransition::TurnFaceUp,
                    if_cant: &[]
                },
                Effect::MoveAndModify {
                    subject: MoveSubject::AllInZone {
                        zone: ZoneSel::LinkedExile,
                        filter: &Filter::HasType(TypeSet::CREATURE)
                    },
                    expected_origin: Some(ZoneRef::Exile),
                    blink: false,
                    owner_control: false,
                    tapped: false,
                    face: None,
                    counters: None,
                    modifiers: &[],
                    duration: Duration::Indefinitely,
                    attach_source: false,
                    when_source_leaves: None
                }
            ]
        ),
    ],
);
