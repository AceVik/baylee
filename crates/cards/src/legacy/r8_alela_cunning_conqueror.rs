//! Alela, Cunning Conqueror before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::FAERIE),
    Filter::ControlledByYou,
]);

card!(
    index = index::ALELA_CUNNING_CONQUEROR,
    oracle_id = "1cae5752-b4af-4a8f-8c8c-2493e163083b",
    scryfall_id = "79ba5c35-6e5c-406a-b95f-844d5ec296ab",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Blue]),
    commander = CommanderRule::Legendary,
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Alela, Cunning Conqueror",
        mana_cost = mana!("{2}{U}{B}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::FAERIE, subtypes::creature::WARLOCK],
        power = Some(2),
        toughness = Some(4),
    ),],
    abilities = &[
        triggered!(
            Trigger::NthSpellCast {
                n: 1,
                filter: &Filter::ControlledByYou
            },
            &[Effect::CreateToken {
                token: &generated_tokens::FAERIE_ROGUE_1_1_BLACK_FLYING
            }],
            condition = Some(Condition::OpponentsTurn)
        ),
        triggered!(
            Trigger::OneOrMoreDealCombatDamageToPlayer(&TRIGGER1),
            &[Effect::Goad {
                target: TargetSpec::ObjectOfEventPlayer(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::ObjectOfEventPlayer(
                &Filter::CREATURE
            )))
        ),
    ],
);
