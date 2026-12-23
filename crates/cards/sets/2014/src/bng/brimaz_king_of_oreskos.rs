//! Brimaz, King of Oreskos — {1}{W}{W} — Legendary Creature — Cat Soldier
//! Oracle: Vigilance
//! Oracle: Whenever Brimaz attacks, create a 1/1 white Cat Soldier creature token with vigilance that's attacking.
//! Oracle: Whenever Brimaz blocks a creature, create a 1/1 white Cat Soldier creature token with vigilance that's blocking that creature.
//! Set: J25 #58 — Foundations Jumpstart | Scryfall ID: f2fd4bf5-7ed6-4a90-b0ba-ba886342859a | Oracle ID: 49471b65-be9d-4ded-b2e5-dfc81b306b54
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static CAT_SOLDIER: Effect = Effect::CreateToken {
    token: &generated_tokens::CAT_SOLDIER_1_1_WHITE_VIGILANCE,
};

card!(
    index = index::BRIMAZ_KING_OF_ORESKOS,
    oracle_id = "49471b65-be9d-4ded-b2e5-dfc81b306b54",
    scryfall_id = "f2fd4bf5-7ed6-4a90-b0ba-ba886342859a",
    color_identity = ColorSet::from_slice(&[Color::White]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    keywords = KeywordSet::VIGILANCE,
    faces = &[face!(
        name = "Brimaz, King of Oreskos",
        mana_cost = mana!("{1}{W}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::CAT, subtypes::creature::SOLDIER],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[CAT_SOLDIER, Effect::JoinAttack(DefinedObjects::Found)]
        ),
        triggered!(
            Trigger::BlocksCreature(&Filter::Any),
            &[
                CAT_SOLDIER,
                Effect::JoinBlock {
                    creatures: DefinedObjects::Found,
                    attacker: TargetSpec::EventObject
                }
            ]
        ),
    ],
);
