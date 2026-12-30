//! Varchild, Betrayer of Kjeldor before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static GAIN_CONTROL1: Filter = Filter::HasSubtype(subtypes::creature::SURVIVOR);

card!(
    index = index::VARCHILD_BETRAYER_OF_KJELDOR,
    oracle_id = "26ae37ab-91f8-4113-beb0-1154f9b62d28",
    scryfall_id = "7849b360-afad-4f50-b455-3d118f7bfcd0",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Varchild, Betrayer of Kjeldor",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::KNIGHT],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&Filter::This),
            &[Effect::CreateTokensFor {
                player: PlayerRel::DamagedPlayer,
                token: &generated_tokens::SURVIVOR_1_1_RED,
                amount: Amount::EventAmount
            }]
        ),
        static_ability!(
            Filter::And(&[
                Filter::HasSubtype(subtypes::creature::SURVIVOR),
                Filter::ControlledByOpponent
            ]),
            Modifier::AddKeyword(KeywordSet::CANT_BLOCK)
        ),
        static_ability!(
            Filter::And(&[
                Filter::CREATURE,
                Filter::HasSubtype(subtypes::creature::SURVIVOR),
                Filter::ControlledByOpponent
            ]),
            Modifier::CantAttackYouOrYourPlaneswalkers
        ),
        triggered!(
            Trigger::LeavesBattlefield(&Filter::This),
            &[Effect::GainControlAll {
                filter: &GAIN_CONTROL1,
                to: PlayerRel::You
            }]
        ),
    ],
);
