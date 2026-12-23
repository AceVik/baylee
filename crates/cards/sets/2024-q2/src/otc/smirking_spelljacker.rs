//! Smirking Spelljacker — {4}{U} — Creature — Djinn Wizard Rogue
//! Oracle: Flash
//! Oracle: Flying
//! Oracle: When this creature enters, exile target spell an opponent controls.
//! Oracle: Whenever this creature attacks, if a card is exiled with it, you may cast the exiled card without paying its mana cost.
//! Set: OTC #16 — Outlaws of Thunder Junction Commander | Scryfall ID: 01d1e394-1b0c-4b40-ba85-f55973703d41 | Oracle ID: b23c28ec-dc4d-4072-8fd8-6640a104335a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SMIRKING_SPELLJACKER,
    oracle_id = "b23c28ec-dc4d-4072-8fd8-6640a104335a",
    scryfall_id = "01d1e394-1b0c-4b40-ba85-f55973703d41",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    keywords = KeywordSet::FLASH.union(KeywordSet::FLYING),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Smirking Spelljacker",
        mana_cost = mana!("{4}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[
            subtypes::creature::DJINN,
            subtypes::creature::WIZARD,
            subtypes::creature::ROGUE
        ],
        power = Some(3),
        toughness = Some(3),
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::exile_linked(TargetSpec::Spell(
                &Filter::ControlledByOpponent
            ))],
            targets = Some(TargetReq::one(TargetSpec::Spell(
                &Filter::ControlledByOpponent
            )))
        ),
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::Play {
                source: PlaySource::LinkedExile,
                filter: &Filter::Any,
                controller: PlayerRel::You,
                count: PlayCount::One,
                cost: PlayCostMode::WithoutPayingManaCost,
                cast_only: true,
                copy: false,
                exile_instead_of_graveyard: false,
                optional: true
            }],
            condition = Some(Condition::AmountAtLeast(
                Amount::CountOf {
                    filter: &Filter::Any,
                    zone: ZoneSel::LinkedExile
                },
                1
            ))
        ),
    ],
);
