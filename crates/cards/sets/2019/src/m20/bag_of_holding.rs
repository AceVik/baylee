//! Bag of Holding — {1} — Artifact
//! Oracle: Whenever you discard a card, exile that card from your graveyard.
//! Oracle: {2}, {T}: Draw a card, then discard a card.
//! Oracle: {4}, {T}, Sacrifice this artifact: Return all cards exiled with this artifact to their owner's hand.
//! Set: CLB #299 — Commander Legends: Battle for Baldur's Gate | Scryfall ID: 290f4b4f-4f48-4031-b62a-91a0d6716ddd | Oracle ID: 63c04040-e109-494e-baa6-c639a6c9a996
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static IN_A_GRAVEYARD: Filter = Filter::InZone(ZoneRef::Graveyard);

card!(
    index = index::BAG_OF_HOLDING,
    oracle_id = "63c04040-e109-494e-baa6-c639a6c9a996",
    scryfall_id = "290f4b4f-4f48-4031-b62a-91a0d6716ddd",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bag of Holding",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        // Only from the graveyard: a card discarded into exile (madness) stays
        // where it is and is not exiled with the Bag.
        triggered!(
            Trigger::Discarded {
                who: PlayerRel::You,
                filter: &Filter::Any
            },
            &[Effect::IfEventObjectMatches {
                filter: &IN_A_GRAVEYARD,
                then: &[Effect::ExileLinked {
                    target: TargetSpec::EventObject,
                    until: None
                }]
            }]
        ),
        activated!(
            cost!("{2}", TapSelf),
            &[
                Effect::draw(1),
                Effect::DiscardForPlayers {
                    who: PlayerRel::You,
                    count: 1
                }
            ]
        ),
        activated!(
            cost!("{4}", TapSelf, SacrificeSelf),
            &[Effect::ReturnLinkedExile { to: ZoneRef::Hand }]
        ),
    ],
);
