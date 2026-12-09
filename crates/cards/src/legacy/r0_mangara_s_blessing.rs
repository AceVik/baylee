//! Mangara's Blessing as rules revision 0 plays it.
//! The Partial definition from before its completion in revision 1, a
//! verbatim copy, so a record from before it replays with the hashes it
//! holds. Never edit.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MANGARA_S_BLESSING,
    oracle_id = "5d9431de-7cf0-43d4-9b86-e0ef4a7756f9",
    scryfall_id = "b0125f79-ff68-4fb9-b309-8d277259f323",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Partial(
        "Trigger::DiscardedThisByOpponent records the pre-move hand version without a graveyard departure successor, so the delayed end-step trigger cannot return this card from the graveyard to your hand; casting this spell gains 5 life and discarding it to an opponent's spell or ability gains 2 life"
    ),
    faces = &[face!(
        name = "Mangara's Blessing",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[
        spell!(&[Effect::GainLife {
            amount: Amount::Fixed(5),
        }]),
        triggered!(
            Trigger::DiscardedThisByOpponent,
            &[Effect::GainLife {
                amount: Amount::Fixed(2),
            }],
        ),
    ],
);
