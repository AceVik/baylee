//! Wizard's Spellbook — {5}{U}{U} — Artifact — Book
//! Oracle: {T}: Exile target instant or sorcery card from a graveyard. Roll a d20. Activate only as a sorcery.
//! Oracle: 1—9 | Copy that card. You may cast the copy.
//! Oracle: 10—19 | Copy that card. You may cast the copy by paying {1} rather than paying its mana cost.
//! Oracle: 20 | Copy each card exiled with this artifact. You may cast any number of the copies without paying their mana costs.
//! Set: AFR #82 — Adventures in the Forgotten Realms | Scryfall ID: b6ed0a4c-0234-4341-8dcb-5eea6a9632e7 | Oracle ID: 740fe41a-16bb-4c97-a03c-f678f15a0a0c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

/// "Copy that card. You may cast the copy" at a price of its own.
const fn cast_a_copy(cost: PlayCostMode) -> Effect {
    Effect::Play {
        source: PlaySource::Subject(TargetSpec::EventObject),
        filter: &Filter::Any,
        controller: PlayerRel::You,
        count: PlayCount::One,
        cost,
        cast_only: true,
        copy: true,
        exile_instead_of_graveyard: false,
        optional: true,
    }
}
static AT_ITS_COST: &[Effect] = &[Effect::ForEachRemembered {
    filter: &Filter::Any,
    effects: &[cast_a_copy(PlayCostMode::Normal)],
}];
static FOR_ONE: &[Effect] = &[Effect::ForEachRemembered {
    filter: &Filter::Any,
    effects: &[cast_a_copy(PlayCostMode::Alternative(mana!("{1}")))],
}];
static EVERY_CARD_FOR_NOTHING: &[Effect] = &[Effect::Play {
    source: PlaySource::LinkedExile,
    filter: &Filter::Any,
    controller: PlayerRel::You,
    count: PlayCount::All,
    cost: PlayCostMode::WithoutPayingManaCost,
    cast_only: true,
    copy: true,
    exile_instead_of_graveyard: false,
    optional: true,
}];
static IN_A_GRAVEYARD: TargetSpec =
    TargetSpec::CardInGraveyard(&Filter::INSTANT_OR_SORCERY, PlayerRel::EachPlayer);

card!(
    index = index::WIZARD_S_SPELLBOOK,
    oracle_id = "740fe41a-16bb-4c97-a03c-f678f15a0a0c",
    scryfall_id = "b6ed0a4c-0234-4341-8dcb-5eea6a9632e7",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Wizard's Spellbook",
        mana_cost = mana!("{5}{U}{U}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::BOOK],
    ),],
    abilities = &[activated!(
        cost!(TapSelf),
        &[Effect::CaptureAffected {
            first: &[Effect::exile_linked(IN_A_GRAVEYARD)],
            then: &[
                Effect::RollDice {
                    count: Amount::Fixed(1),
                    sides: 20,
                    modifier: 0
                },
                Effect::IfDieRollInRange {
                    min: 0,
                    max: 9,
                    then: AT_ITS_COST,
                    otherwise: &[Effect::IfDieRollInRange {
                        min: 10,
                        max: 19,
                        then: FOR_ONE,
                        otherwise: EVERY_CARD_FOR_NOTHING
                    }]
                }
            ]
        }],
        targets = Some(TargetReq::one(IN_A_GRAVEYARD)),
        timing = ActivationTiming::SorcerySpeed
    ),],
);
