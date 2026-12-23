//! Cornered Market — {2}{W} — Enchantment
//! Oracle: Players can't cast spells with the same name as a nontoken permanent.
//! Oracle: Players can't play nonbasic lands with the same name as a nontoken permanent.
//! Set: MMQ #14 — Mercadian Masques | Scryfall ID: 0d4f3c1d-d25e-4263-ab2b-19534c852678 | Oracle ID: 1784bbaa-67b1-4bd1-bf77-53da2bfbf7fc
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static NONTOKEN: Filter = Filter::Not(&Filter::IsToken);
/// "Players can't cast spells with the same name as a nontoken permanent."
static TAKEN_SPELL: Filter =
    Filter::And(&[Filter::NONLAND, Filter::SharesNameWithPermanent(&NONTOKEN)]);
/// "Players can't play nonbasic lands with the same name as a nontoken
/// permanent."
static TAKEN_LAND: Filter = Filter::And(&[
    Filter::NONBASIC_LAND,
    Filter::SharesNameWithPermanent(&NONTOKEN),
]);

card!(
    index = index::CORNERED_MARKET,
    oracle_id = "1784bbaa-67b1-4bd1-bf77-53da2bfbf7fc",
    scryfall_id = "0d4f3c1d-d25e-4263-ab2b-19534c852678",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Cornered Market",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(
            Filter::Any,
            Modifier::PlayersCantCast {
                who: PlayerRel::EachPlayer,
                filter: &TAKEN_SPELL
            }
        ),
        static_ability!(Filter::Any, Modifier::PlayersCantPlay(&TAKEN_LAND)),
    ],
);
