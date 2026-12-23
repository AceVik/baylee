//! Chandra, Acolyte of Flame — {1}{R}{R} — Legendary Planeswalker — Chandra
//! Oracle: 0: Put a loyalty counter on each red planeswalker you control.
//! Oracle: 0: Create two 1/1 red Elemental creature tokens. They gain haste. Sacrifice them at the beginning of the next end step.
//! Oracle: −2: You may cast target instant or sorcery card with mana value 3 or less from your graveyard. If that spell would be put into your graveyard, exile it instead.
//! Set: M20 #126 — Core Set 2020 | Scryfall ID: 2cabfcfe-012e-4cab-bba2-24052eac0946 | Oracle ID: 626e8acc-20da-496c-9a79-bfbf7529c01d
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static RED_PLANESWALKER: Filter = Filter::And(&[
    Filter::HasType(TypeSet::PLANESWALKER),
    Filter::HasColor(ColorSet::from_slice(&[Color::Red])),
    Filter::ControlledByYou,
]);

static SMALL_SPELL: Filter = Filter::And(&[Filter::INSTANT_OR_SORCERY, Filter::CmcAtMost(3)]);

card!(
    index = index::CHANDRA_ACOLYTE_OF_FLAME,
    oracle_id = "626e8acc-20da-496c-9a79-bfbf7529c01d",
    scryfall_id = "2cabfcfe-012e-4cab-bba2-24052eac0946",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Chandra, Acolyte of Flame",
        mana_cost = mana!("{1}{R}{R}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::CHANDRA],
        loyalty = Some(4),
    ),],
    abilities = &[
        loyalty!(
            0,
            &[Effect::AddCounterFilter {
                filter: &RED_PLANESWALKER,
                kind: CounterKind::Loyalty,
                amount: Amount::Fixed(1)
            }]
        ),
        loyalty!(
            0,
            &[
                Effect::CreateTokenN {
                    token: &generated_tokens::ELEMENTAL_1_1_RED,
                    amount: Amount::Fixed(2)
                },
                // "They gain haste" has no end: it is theirs for as long as they are.
                Effect::RepeatEachObject {
                    zone: ZoneSel::Battlefield,
                    filter: &Filter::Any,
                    only_found: true,
                    then: &[Effect::PumpEventObject {
                        power: Amount::Fixed(0),
                        toughness: Amount::Fixed(0),
                        keywords: KeywordSet::HASTE,
                        duration: Duration::Indefinitely
                    }]
                },
                Effect::AtNextEndStepForCreatedTokens {
                    effects: &[Effect::IfEventObjectMatches {
                        filter: &Filter::ControlledByYou,
                        then: &[Effect::SacrificeEvent]
                    }]
                }
            ]
        ),
        loyalty!(
            -2,
            &[Effect::Play {
                source: PlaySource::Subject(TargetSpec::CardInGraveyard(
                    &SMALL_SPELL,
                    PlayerRel::You
                )),
                filter: &Filter::Any,
                controller: PlayerRel::You,
                count: PlayCount::One,
                cost: PlayCostMode::Normal,
                cast_only: true,
                copy: false,
                exile_instead_of_graveyard: true,
                optional: true
            }],
            targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &SMALL_SPELL,
                PlayerRel::You
            )))
        ),
    ],
);
