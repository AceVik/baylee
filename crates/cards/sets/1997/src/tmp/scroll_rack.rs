//! Scroll Rack — {2} — Artifact
//! Oracle: {1}, {T}: Exile any number of cards from your hand face down. Put that many cards from the top of your library into your hand. Then look at the exiled cards and put them on top of your library in any order.
//! Set: CMR #337 — Commander Legends | Scryfall ID: dfaaa58d-89bb-4cb3-96a6-b480e6f6954e | Oracle ID: 648bd03d-247e-4d6f-87a9-12a67688cbf5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::SCROLL_RACK,
    oracle_id = "648bd03d-247e-4d6f-87a9-12a67688cbf5",
    scryfall_id = "dfaaa58d-89bb-4cb3-96a6-b480e6f6954e",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Scroll Rack",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        // The outer capture knows the cards as they were chosen, the inner one as
        // they lie in exile (CR 400.7). "Then look at the exiled cards" comes within
        // the same resolution, so they are the player's to see from the start.
        activated!(
            cost!("{1}", TapSelf),
            &[Effect::CaptureAffected {
                first: &[Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Hand(PlayerRel::You),
                    filter: &Filter::Any,
                    min: 0,
                    max: Amount::Fixed(u32::MAX),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::None,
                    then: &[],
                    for_unchosen: &[]
                }],
                then: &[Effect::CaptureAffected {
                    first: &[Effect::ExileFaceDown {
                        cards: HiddenCards::Defined(DefinedObjects::Remembered),
                        seen_by: HiddenSight::You
                    }],
                    then: &[
                        Effect::PeekAndReveal {
                            library: PlayerRel::You,
                            count: Amount::RememberedCount,
                            reveal_all: false,
                            reveal_chosen: false,
                            filter: &Filter::Any,
                            min_pick: 0,
                            max_pick: 0,
                            picked: PeekPickDest::StayOnTop,
                            rest: PeekRestDest::Hand,
                            if_picked: &[]
                        },
                        Effect::PutOnTopInAnyOrder {
                            cards: DefinedObjects::Remembered
                        }
                    ]
                }]
            }]
        ),
    ],
);
