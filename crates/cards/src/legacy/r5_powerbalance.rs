//! Powerbalance as rules revision 5 holds it: its "you may" was asked twice,
//! one question inside the other. Fixed in revision 6
//! (`COMPAT(rules_revision 6)`). A verbatim copy of the definition from before
//! the fix, so a record from before it replays with the hashes it holds. Never
//! edit.

use baylee_cards_dsl::prelude::*;

static PLAY1: Filter = Filter::And(&[
    Filter::NONLAND,
    Filter::CmcEqualsAmount(&Amount::EventManaValue),
]);

card!(
    index = index::POWERBALANCE,
    oracle_id = "8be368dc-6212-4627-989e-077eea78f30d",
    scryfall_id = "aff7c0bb-1210-4aeb-b5f8-1387eb633b0f",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Powerbalance",
        mana_cost = mana!("{R}{R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[triggered!(
        Trigger::SpellCast(&Filter::ControlledByOpponent),
        &[Effect::MayDo {
            effects: &[Effect::MayDo {
                effects: &[Effect::CaptureAffected {
                    first: &[Effect::PeekAndReveal {
                        library: PlayerRel::You,
                        count: Amount::Fixed(1),
                        reveal_all: true,
                        reveal_chosen: false,
                        filter: &Filter::Any,
                        min_pick: 0,
                        max_pick: 0,
                        picked: PeekPickDest::StayOnTop,
                        rest: PeekRestDest::StayInOrder,
                        if_picked: &[]
                    }],
                    then: &[Effect::ForEachRemembered {
                        filter: &PLAY1,
                        effects: &[Effect::Play {
                            source: PlaySource::Subject(TargetSpec::EventObject),
                            filter: &Filter::Any,
                            controller: PlayerRel::You,
                            count: PlayCount::One,
                            cost: PlayCostMode::WithoutPayingManaCost,
                            cast_only: true,
                            copy: false,
                            exile_instead_of_graveyard: false,
                            optional: true
                        }]
                    }]
                }]
            }]
        }]
    ),],
);
