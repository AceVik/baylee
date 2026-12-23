//! The Night of the Doctor — {4}{W}{W} — Enchantment — Saga
//! Oracle: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after II.)
//! Oracle: I — Destroy all creatures.
//! Oracle: II — Return target legendary creature card from your graveyard to the battlefield. Put your choice of a first strike, vigilance, or lifelink counter on it.
//! Set: WHO #24 — Doctor Who | Scryfall ID: 513d33fb-becc-4804-806a-764d08fc7b7d | Oracle ID: a9c1fa95-34a8-42ef-af2f-1394df23cad8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::THE_NIGHT_OF_THE_DOCTOR,
    oracle_id = "a9c1fa95-34a8-42ef-af2f-1394df23cad8",
    scryfall_id = "513d33fb-becc-4804-806a-764d08fc7b7d",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Night of the Doctor",
        mana_cost = mana!("{4}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::SAGA],
    ),],
    abilities = &[
        chapter!(
            1,
            &[Effect::DestroyAll {
                filter: &Filter::CREATURE,
                no_regen: false
            }]
        ),
        chapter!(
            2,
            &[Effect::CaptureAffected {
                first: &[Effect::GraveyardToBattlefield {
                    target: TargetSpec::CardInGraveyard(
                        &Filter::LEGENDARY_CREATURE,
                        PlayerRel::You
                    ),
                    owner_control: false,
                    counters: None
                }],
                then: &[Effect::ForEachRemembered {
                    filter: &Filter::Any,
                    effects: &[Effect::PutCounterChoice {
                        target: TargetSpec::EventObject,
                        choices: &[
                            CounterKind::FirstStrike,
                            CounterKind::Vigilance,
                            CounterKind::Lifelink
                        ],
                        amount: Amount::Fixed(1)
                    }]
                }]
            }],
            targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
                &Filter::LEGENDARY_CREATURE,
                PlayerRel::You
            )))
        ),
    ],
);
