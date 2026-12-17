//! Spellbinder as rules revision 2 holds it: the definition the reader wrote
//! before reader rules this file had not been regenerated through, until the
//! full run of 17.12.2026. Fixed in revision 3 (`COMPAT(rules_revision 3)`). A
//! verbatim copy of the definition from before the fix, so a record from before
//! it replays with the hashes it holds. Never edit.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static IMPRINT1: Filter = Filter::HasType(TypeSet::INSTANT);

static TRIGGER2: Filter = Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource]);

card!(
    index = index::SPELLBINDER,
    oracle_id = "da50989e-4fd4-4353-afd5-9c1354330ec2",
    scryfall_id = "4d193d4f-1beb-4938-b3fb-b2e96d0c9ec4",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Spellbinder",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::EQUIPMENT],
    ),],
    abilities = &[
        equip!(cost!("{4}")),
        triggered!(
            Trigger::ETB,
            &[Effect::MayDo {
                effects: &[Effect::ExileChosenFromHandWithSource(&IMPRINT1)]
            }]
        ),
        triggered!(
            Trigger::DealsCombatDamageToPlayer(&TRIGGER2),
            &[Effect::Play {
                source: PlaySource::LinkedExile,
                filter: &Filter::Any,
                controller: PlayerRel::You,
                count: PlayCount::All,
                cost: PlayCostMode::WithoutPayingManaCost,
                cast_only: true,
                copy: true,
                exile_instead_of_graveyard: false,
                optional: true
            }]
        ),
    ],
);
