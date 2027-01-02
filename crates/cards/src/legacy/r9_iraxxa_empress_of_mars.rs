//! Iraxxa, Empress of Mars as rules revision 9 holds it: a card cast from
//! another player's hand counts as cast from "your hand". Fixed in revision 10
//! (`COMPAT(rules_revision 10)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter =
    Filter::And(&[Filter::Not(&Filter::CastFromHand), Filter::ControlledByYou]);

card!(
    index = index::IRAXXA_EMPRESS_OF_MARS,
    oracle_id = "52925539-423a-42ec-91b9-0d39e7df565c",
    scryfall_id = "0861a74a-a4d5-4b9f-8c62-74cdfcc67825",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::TRAMPLE.union(KeywordSet::BATTLE_CRY),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Iraxxa, Empress of Mars",
        mana_cost = mana!("{2}{R}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::ALIEN, subtypes::creature::WARRIOR],
        power = Some(5),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&TRIGGER1),
        &[Effect::CreateToken {
            token: &generated_tokens::ALIEN_WARRIOR_2_2_RED
        }]
    ),],
);
