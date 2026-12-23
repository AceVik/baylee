//! S.S. Botany Bay — {3} — Legendary Artifact — Spacecraft
//! Oracle: {T}: Each opponent exiles a card from their graveyard. You may exile a card from your graveyard.
//! Oracle: Station
//! Oracle: 8+ | Flying
//! Oracle: 8+ | Whenever S.S. Botany Bay deals combat damage to a player, return each creature card you own exiled with it to the battlefield.
//! Set: TRC #120 — Star Trek Commander | Scryfall ID: 67ab2c2a-0bc7-4672-bf50-53c96e126859 | Oracle ID: 8284c6ae-d86e-4f72-81da-7d3f9861fd12
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static YOUR_CREATURE_CARD: Filter = Filter::And(&[Filter::CREATURE, Filter::OwnedByYou]);

card!(
    index = index::S_S_BOTANY_BAY,
    oracle_id = "8284c6ae-d86e-4f72-81da-7d3f9861fd12",
    scryfall_id = "67ab2c2a-0bc7-4672-bf50-53c96e126859",
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "S.S. Botany Bay",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::artifact::SPACECRAFT],
        power = Some(3),
        toughness = Some(5),
    ),],
    abilities = &[
        activated!(
            Cost::TAP,
            &[
                // Every opponent chooses in turn order, then the cards leave
                // together (CR 101.4).
                Effect::CaptureAffected {
                    first: &[Effect::ForEachPlayer {
                        players: PlayerRel::EachOpponent,
                        effects: &[Effect::ChooseCard {
                            chooser: PlayerRel::EventPlayer,
                            zone: ChooseZone::Graveyard(PlayerRel::EventPlayer),
                            filter: &Filter::Any,
                            min: 1,
                            max: Amount::Fixed(1),
                            movement: ChooseMove::None,
                            then: &[]
                        }]
                    }],
                    then: &[Effect::MoveRemembered(ChooseMove::ExileLinked)]
                },
                Effect::ChooseCard {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Graveyard(PlayerRel::You),
                    filter: &Filter::Any,
                    min: 0,
                    max: Amount::Fixed(1),
                    movement: ChooseMove::ExileLinked,
                    then: &[]
                }
            ]
        ),
        // Station (CR 702.184a).
        activated!(
            cost!(TapOther(&Filter::ANOTHER_CREATURE_YOU_CONTROL)),
            &[Effect::AddCounter {
                kind: CounterKind::Charge,
                amount: Amount::TappedPower
            }],
            timing = ActivationTiming::SorcerySpeed
        ),
        static_ability!(
            Filter::This,
            Modifier::AddTypeIfCountersAtLeast {
                kind: CounterKind::Charge,
                at_least: 8,
                types: TypeSet::CREATURE
            }
        ),
        static_ability!(
            Filter::This,
            Modifier::AddKeywordIfCountersAtLeast {
                kind: CounterKind::Charge,
                at_least: 8,
                keywords: KeywordSet::FLYING
            }
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::MoveAndModify {
                subject: MoveSubject::AllInZone {
                    zone: ZoneSel::LinkedExile,
                    filter: &YOUR_CREATURE_CARD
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
            }],
            condition = Some(Condition::Station(8))
        ),
    ],
);
