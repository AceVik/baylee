//! From the Catacombs — {3}{B}{B} — Sorcery
//! Oracle: Put target creature card from a graveyard onto the battlefield under your control with a corpse counter on it. You take the initiative. If that creature would leave the battlefield, exile it instead of putting it anywhere else.
//! Oracle: Escape—{3}{B}{B}, Exile five other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
//! Set: CLB #671 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 08737950-4662-4d36-a1ea-6fd87e38c02b | Oracle ID: cc21b29f-2d1a-4769-9b65-f92bd2ca1cc8
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

const RISEN: TargetSpec = TargetSpec::CardInGraveyard(&Filter::CREATURE, PlayerRel::EachPlayer);

card!(
    index = index::FROM_THE_CATACOMBS,
    oracle_id = "cc21b29f-2d1a-4769-9b65-f92bd2ca1cc8",
    scryfall_id = "08737950-4662-4d36-a1ea-6fd87e38c02b",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "From the Catacombs",
        mana_cost = mana!("{3}{B}{B}"),
        types = TypeSet::SORCERY,
        escape = Some(Escape {
            cost: mana!("{3}{B}{B}"),
            exile: 5
        }),
    ),],
    abilities = &[spell!(
        &[
            Effect::GraveyardToBattlefield {
                target: RISEN,
                owner_control: false,
                counters: Some((counters::CORPSE, 1))
            },
            Effect::TakeInitiative(PlayerRel::You),
            Effect::ModifyTargets {
                modifier: Modifier::ExileInsteadOfLeavingBattlefield,
                duration: Duration::Indefinitely
            }
        ],
        targets = Some(TargetReq::one(RISEN))
    ),],
);
