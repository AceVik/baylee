//! The Lost and the Damned — {1}{U}{R} — Enchantment
//! Oracle: Whenever a land you control enters from anywhere other than your hand or you cast a spell from anywhere other than your hand, create a 3/3 red Spawn creature token.
//! Set: 40K #129 — Warhammer 40,000 Commander | Scryfall ID: 9a53cf96-b47f-48f0-b9cc-3330ae546a87 | Oracle ID: 22e70ad0-1a9c-4d9e-8cc1-ebea485282ca
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static FROM_YOUR_HAND: Filter = Filter::And(&[
    Filter::EnteredCurrentZoneThisTurn(Some(ZoneRef::Hand)),
    Filter::OwnedByYou,
]);

static LAND_FROM_ELSEWHERE: Filter = Filter::And(&[
    Filter::LAND,
    Filter::ControlledByYou,
    Filter::Not(&FROM_YOUR_HAND),
]);

static CAST_FROM_YOUR_HAND: Filter =
    Filter::And(&[Filter::CastFromZone(ZoneRef::Hand), Filter::OwnedByYou]);

static SPELL_FROM_ELSEWHERE: Filter =
    Filter::And(&[Filter::ControlledByYou, Filter::Not(&CAST_FROM_YOUR_HAND)]);

const A_SPAWN: Effect = Effect::CreateToken {
    token: &generated_tokens::SPAWN_3_3_RED,
};

card!(
    index = index::THE_LOST_AND_THE_DAMNED,
    oracle_id = "22e70ad0-1a9c-4d9e-8cc1-ebea485282ca",
    scryfall_id = "9a53cf96-b47f-48f0-b9cc-3330ae546a87",
    color_identity = ColorSet::from_slice(&[Color::Red, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "The Lost and the Damned",
        mana_cost = mana!("{1}{U}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(Trigger::EntersBattlefield(&LAND_FROM_ELSEWHERE), &[A_SPAWN]),
        triggered!(Trigger::SpellCast(&SPELL_FROM_ELSEWHERE), &[A_SPAWN]),
    ],
);
