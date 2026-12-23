//! Spider-Woman, Secret Agent — {3}{W/U} — Legendary Creature — Spider Human Spy Hero
//! Oracle: Flash
//! Oracle: When Spider-Woman enters, tap target creature an opponent controls. That creature can't become untapped for as long as you control Spider-Woman.
//! Set: MSH #229 — Marvel Super Heroes | Scryfall ID: a0325cb5-4c43-418a-8f1b-cf5bf29e74d7 | Oracle ID: 04e53f36-9f16-4678-9caf-9afda85f76b4
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SPIDER_WOMAN_SECRET_AGENT,
    oracle_id = "04e53f36-9f16-4678-9caf-9afda85f76b4",
    scryfall_id = "a0325cb5-4c43-418a-8f1b-cf5bf29e74d7",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Blue]),
    keywords = KeywordSet::FLASH,
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Spider-Woman, Secret Agent",
        mana_cost = mana!("{3}{W/U}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[
            subtypes::creature::SPIDER,
            subtypes::creature::HUMAN,
            subtypes::creature::SPY,
            subtypes::creature::HERO,
        ],
        power = Some(1),
        toughness = Some(4),
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[
            Effect::TapTarget,
            Effect::ModifyTargets {
                modifier: Modifier::CantBecomeUntapped,
                duration: Duration::WhileYouControlSource
            }
        ],
        targets = Some(TargetReq::one(TargetSpec::Object(
            &Filter::OPPONENT_CREATURE
        )))
    ),],
);
