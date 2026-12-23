//! Valiant Rescuer — {1}{W} — Creature — Human Soldier
//! Oracle: Whenever you cycle another card for the first time each turn, create a 1/1 white Human Soldier creature token.
//! Oracle: Cycling {2} ({2}, Discard this card: Draw a card.)
//! Set: IKO #36 — Ikoria: Lair of Behemoths | Scryfall ID: a2b13ff6-67e9-4760-aef4-a8548ea44344 | Oracle ID: c9de9f0b-bf07-4171-b54d-69033424a212
// IMPLEMENTED — written by hand from the Oracle text.

use crate::tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::VALIANT_RESCUER,
    oracle_id = "c9de9f0b-bf07-4171-b54d-69033424a212",
    scryfall_id = "a2b13ff6-67e9-4760-aef4-a8548ea44344",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Valiant Rescuer",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(1),
    ),],
    abilities = &[
        triggered!(
            Trigger::FirstEachTurn(&Trigger::Cycled {
                by: PlayerRel::You,
                filter: &Filter::Another
            }),
            &[Effect::CreateToken {
                token: &tokens::HUMAN_SOLDIER_1_1_WHITE
            }]
        ),
        activated!(
            cost!("{2}", DiscardSelf),
            &[Effect::draw(1)],
            zone = ActivationZone::Hand
        ),
    ],
);
