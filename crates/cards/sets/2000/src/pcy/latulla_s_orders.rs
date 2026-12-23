//! Latulla's Orders — {1}{R} — Enchantment — Aura
//! Oracle: Flash
//! Oracle: Enchant creature
//! Oracle: Whenever enchanted creature deals combat damage to defending player, you may destroy target artifact that player controls.
//! Set: PCY #96 — Prophecy | Scryfall ID: a56cd728-5c3c-4fd6-bb01-0bf0875508c7 | Oracle ID: 2f3c66db-efc1-4571-a4db-371a3d532615
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static THAT_PLAYERS_ARTIFACT: TargetSpec = TargetSpec::ObjectOfEventPlayer(&Filter::ARTIFACT);

card!(
    index = index::LATULLA_S_ORDERS,
    oracle_id = "2f3c66db-efc1-4571-a4db-371a3d532615",
    scryfall_id = "a56cd728-5c3c-4fd6-bb01-0bf0875508c7",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Latulla's Orders",
        mana_cost = mana!("{1}{R}"),
        types = TypeSet::ENCHANTMENT,
        subtypes = &[subtypes::enchantment::AURA],
        keywords = KeywordSet::FLASH,
    ),],
    abilities = &[
        spell!(
            &[Effect::AttachSelf {
                target: TargetSpec::Object(&Filter::CREATURE)
            }],
            targets = Some(TargetReq::one(TargetSpec::Object(&Filter::CREATURE)))
        ),
        triggered!(
            Trigger::DamageAtOnce {
                source: &Filter::AttachedToBySource,
                to: DealtTo::DefendingPlayer,
                combat: Some(true),
                once: OncePer::Source
            },
            &[Effect::MayDo {
                effects: &[Effect::destroy(THAT_PLAYERS_ARTIFACT)]
            }],
            targets = Some(TargetReq::one(THAT_PLAYERS_ARTIFACT))
        ),
    ],
);
