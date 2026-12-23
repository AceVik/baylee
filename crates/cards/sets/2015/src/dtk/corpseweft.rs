//! Corpseweft — {2}{B} — Enchantment
//! Oracle: {1}{B}, Exile one or more creature cards from your graveyard: Create a tapped X/X black Zombie Horror creature token, where X is twice the number of cards exiled this way.
//! Set: DTK #92 — Dragons of Tarkir | Scryfall ID: 25cf24e7-2e6e-46e0-aedd-89e17953811c | Oracle ID: 9ffb5615-124e-4848-9e0d-120851bd50e5
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

card!(
    index = index::CORPSEWEFT,
    oracle_id = "9ffb5615-124e-4848-9e0d-120851bd50e5",
    scryfall_id = "25cf24e7-2e6e-46e0-aedd-89e17953811c",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Corpseweft",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[activated!(
        cost!("{1}{B}", ExileFromGraveyardX(&Filter::CREATURE)),
        &[Effect::CreateTokenSized {
            token: &generated_tokens::ZOMBIE_HORROR_X_X_BLACK,
            amount: Amount::Fixed(1),
            power: Amount::Times {
                base: &Amount::X,
                factor: 2
            },
            toughness: Amount::Times {
                base: &Amount::X,
                factor: 2
            },
            who: PlayerRel::You,
            tapped: true,
            attacking: false,
            haste_until_eot: false,
            cleanup: CopyCleanup::None
        }],
        // "One or more creature cards."
        x_value = ActivationX::AtLeast(1)
    ),],
);
