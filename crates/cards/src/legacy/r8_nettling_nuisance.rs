//! Nettling Nuisance before the revision 9 correction. `COMPAT(rules_revision 9)`

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static TRIGGER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::HasSubtype(subtypes::creature::FAERIE),
    Filter::ControlledByYou,
]);

card!(
    index = index::NETTLING_NUISANCE,
    oracle_id = "9662c579-f414-4c2d-b133-0f5f21d5c28a",
    scryfall_id = "5826d347-9160-4471-af6f-ae6712048301",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    keywords = KeywordSet::FLYING,
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Nettling Nuisance",
        mana_cost = mana!("{2}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::FAERIE, subtypes::creature::ROGUE],
        power = Some(3),
        toughness = Some(1),
    ),],
    abilities = &[triggered!(
        Trigger::OneOrMoreDealCombatDamageToPlayer(&TRIGGER1),
        &[
            Effect::CreateTokensFor {
                player: PlayerRel::DamagedPlayer,
                token: &generated_tokens::PIRATE_4_2_RED_AA6F088A4,
                amount: Amount::Fixed(1)
            },
            Effect::RepeatEachObject {
                zone: ZoneSel::Battlefield,
                filter: &Filter::Any,
                only_found: true,
                then: &[Effect::AddTempModifier {
                    target: TargetSpec::EventObject,
                    modifier: Modifier::Goaded,
                    duration: Duration::Indefinitely
                }]
            }
        ]
    ),],
);
