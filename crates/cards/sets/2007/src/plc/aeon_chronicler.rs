//! Aeon Chronicler — {3}{U}{U} — Creature — Avatar
//! Oracle: Aeon Chronicler's power and toughness are each equal to the number of cards in your hand.
//! Oracle: Suspend X—{X}{3}{U}. X can't be 0.
//! Oracle: Whenever a time counter is removed from this card while it's exiled, draw a card.
//! Set: TSR #51 — Time Spiral Remastered | Scryfall ID: 5cec8dcc-8ebb-4640-a5f3-90e6e62c27e5 | Oracle ID: a1399cb8-f22a-487e-b539-2db47b09a790
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::AEON_CHRONICLER,
    oracle_id = "a1399cb8-f22a-487e-b539-2db47b09a790",
    scryfall_id = "5cec8dcc-8ebb-4640-a5f3-90e6e62c27e5",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Aeon Chronicler",
        mana_cost = mana!("{3}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::AVATAR],
        power = Some(0),
        toughness = Some(0),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::CharacteristicPT {
                count: PtCount::CardsInHand(PlayerRel::You),
                toughness_plus: 0
            }
        ),
        activated!(
            cost!("{X}{3}{U}", ExileSelf),
            &[Effect::SuspendWithX],
            x_value = ActivationX::AtLeast(1),
            zone = ActivationZone::Hand
        ),
        triggered!(
            Trigger::TimeCounterRemoved(None),
            &[Effect::draw(1)],
            zone = TriggerZone::Exile
        ),
    ],
);
