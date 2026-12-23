//! Emrakul's Evangel — {2}{G} — Creature — Human Horror
//! Oracle: {T}, Sacrifice this creature and any number of other non-Eldrazi creatures: Create a 3/2 colorless Eldrazi Horror creature token for each creature sacrificed this way.
//! Set: EMN #156 — Eldritch Moon | Scryfall ID: 51c21822-972f-4c20-ac3b-80ba9af101c5 | Oracle ID: 99eb572b-85b1-4d78-aea8-4400a5b7e508
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static OTHER_NON_ELDRAZI: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::Another,
    Filter::Not(&Filter::HasSubtype(subtypes::creature::ELDRAZI)),
]);

card!(
    index = index::EMRAKUL_S_EVANGEL,
    oracle_id = "99eb572b-85b1-4d78-aea8-4400a5b7e508",
    scryfall_id = "51c21822-972f-4c20-ac3b-80ba9af101c5",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Emrakul's Evangel",
        mana_cost = mana!("{2}{G}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::HORROR],
        power = Some(3),
        toughness = Some(2),
    ),],
    abilities = &[activated!(
        cost!(TapSelf, SacrificeSelf, SacrificeX(&OTHER_NON_ELDRAZI)),
        // This creature itself is one of those sacrificed.
        &[Effect::CreateTokenN {
            token: &generated_tokens::ELDRAZI_HORROR_3_2,
            amount: Amount::Plus {
                base: &Amount::X,
                offset: 1
            }
        }]
    ),],
);
