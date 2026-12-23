//! Charismatic Conqueror — {1}{W} — Creature — Vampire Soldier
//! Oracle: Vigilance
//! Oracle: Whenever an artifact or creature an opponent controls enters untapped, they may tap that permanent. If they don't, you create a 1/1 white Vampire creature token with lifelink.
//! Set: LCC #70 — The Lost Caverns of Ixalan Commander | Scryfall ID: 599c934d-bfff-43ce-a545-6e3cde124515 | Oracle ID: 3dcc35f3-74dc-46a8-8aa9-3411189f0547
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static UNTAPPED_OF_AN_OPPONENT: Filter = Filter::And(&[
    Filter::ARTIFACT_OR_CREATURE,
    Filter::ControlledByOpponent,
    Filter::Not(&Filter::Tapped),
]);

card!(
    index = index::CHARISMATIC_CONQUEROR,
    oracle_id = "3dcc35f3-74dc-46a8-8aa9-3411189f0547",
    scryfall_id = "599c934d-bfff-43ce-a545-6e3cde124515",
    color_identity = ColorSet::from_slice(&[Color::White]),
    keywords = KeywordSet::VIGILANCE,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Charismatic Conqueror",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::VAMPIRE, subtypes::creature::SOLDIER],
        power = Some(2),
        toughness = Some(2),
    ),],
    abilities = &[triggered!(
        Trigger::EntersBattlefield(&UNTAPPED_OF_AN_OPPONENT),
        &[Effect::PlayerMayPayCostOr {
            player: PlayerRel::ControllerOfEvent,
            cost: &CostPart::TapOther(&Filter::Reference),
            effect: &Effect::CreateToken {
                token: &generated_tokens::VAMPIRE_1_1_WHITE_LIFELINK
            }
        }]
    ),],
);
