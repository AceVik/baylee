//! Commander's Insight — {X}{U}{U}{U} — Instant
//! Oracle: Target player draws X cards plus an additional card for each time they've cast a commander from the command zone this game.
//! Set: SOC #113 — Secrets of Strixhaven Commander | Scryfall ID: 1a40e4da-a631-4423-b70f-701b27b09f79 | Oracle ID: 54d7d7f8-22cd-4859-b203-924d248b422b
// IMPLEMENTED

use baylee_cards_dsl::prelude::*;

card!(
    index = index::COMMANDER_S_INSIGHT,
    oracle_id = "54d7d7f8-22cd-4859-b203-924d248b422b",
    scryfall_id = "1a40e4da-a631-4423-b70f-701b27b09f79",
    faces = &[face!(
        name = "Commander's Insight",
        mana_cost = mana!("{X}{U}{U}{U}"),
        types = TypeSet::INSTANT,
    )],
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    abilities = &[spell!(
        &[Effect::DrawCardsFor {
            amount: Amount::Sum {
                left: &Amount::X,
                right: &Amount::CommanderCasts(PlayerRel::Chosen),
            },
            who: PlayerRel::Chosen,
        }],
        targets = Some(TargetReq::one(TargetSpec::AnyPlayer))
    )],
);
