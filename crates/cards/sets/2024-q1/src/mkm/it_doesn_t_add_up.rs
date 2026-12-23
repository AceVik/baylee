//! It Doesn't Add Up — {3}{B}{B} — Instant
//! Oracle: Return target creature card from your graveyard to the battlefield. Suspect it. (It has menace and can't block.)
//! Set: MKM #89 — Murders at Karlov Manor | Scryfall ID: fa02dbc2-ad01-47fd-b39e-f0a695029f26 | Oracle ID: dcfc8c59-d032-414d-9da6-125ebcb1366c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::IT_DOESN_T_ADD_UP,
    oracle_id = "dcfc8c59-d032-414d-9da6-125ebcb1366c",
    scryfall_id = "fa02dbc2-ad01-47fd-b39e-f0a695029f26",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "It Doesn't Add Up",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::CaptureAffected {
            first: &[Effect::GraveyardToBattlefield {
                target: TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::You),
                owner_control: false,
                counters: None
            }],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::Suspect {
                    target: TargetSpec::EventObject
                }]
            }]
        }],
        targets = Some(TargetReq::one(TargetSpec::CardInGraveyard(
            &Filter::CREATURE,
            PlayerRel::You
        )))
    ),],
);
