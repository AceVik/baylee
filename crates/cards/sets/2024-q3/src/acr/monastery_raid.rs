//! Monastery Raid — {2}{R} — Sorcery
//! Oracle: Freerunning {X}{R} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
//! Oracle: Exile the top two cards of your library. If this spell's freerunning cost was paid, exile the top X cards of your library instead. You may play the exiled cards until the end of your next turn.
//! Set: ACR #35 — Assassin's Creed | Scryfall ID: 3e2e91f0-3a4e-4388-9460-6756f758316b | Oracle ID: 62f4a2db-6d7c-487b-be37-22f06c1e779e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MONASTERY_RAID,
    oracle_id = "62f4a2db-6d7c-487b-be37-22f06c1e779e",
    scryfall_id = "3e2e91f0-3a4e-4388-9460-6756f758316b",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Monastery Raid",
        mana_cost = mana!("{2}{R}"),
        types = TypeSet::SORCERY,
        alternative_costs = &[AlternativeCost::freerunning(cost!("{X}{R}"))]
    )],
    abilities = &[spell!(&[Effect::IfCondition {
        condition: Condition::AltCostPaid,
        then: &[Effect::ExileTopWithPermission {
            who: PlayerRel::You,
            count: Amount::X,
            permission: ExilePermission::play(PlayWindow::ThroughYourNextTurn)
        }],
        otherwise: &[Effect::ExileTopWithPermission {
            who: PlayerRel::You,
            count: Amount::Fixed(2),
            permission: ExilePermission::play(PlayWindow::ThroughYourNextTurn)
        }]
    }])],
);
