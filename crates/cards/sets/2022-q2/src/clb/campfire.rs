//! Campfire — {1} — Artifact
//! Oracle: {1}, {T}: You gain 2 life.
//! Oracle: {2}, {T}, Exile this artifact: Put all commanders you own from the command zone and from your graveyard into your hand. Then shuffle your graveyard into your library.
//! Set: CMM #374 — Commander Masters | Scryfall ID: 34b64d10-c012-4370-b475-755c4025a348 | Oracle ID: 011ff7a5-6bce-4784-a19b-e74f7b49b8f1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CAMPFIRE,
    oracle_id = "011ff7a5-6bce-4784-a19b-e74f7b49b8f1",
    scryfall_id = "34b64d10-c012-4370-b475-755c4025a348",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Campfire",
        mana_cost = mana!("{1}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        activated!(cost!("{1}", TapSelf), &[Effect::gain_life(2)]),
        activated!(
            cost!("{2}", TapSelf, ExileSelf),
            &[
                // All of them, wherever they lie, and nobody is asked which.
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::AnyOf(&[
                        ChooseZone::Command(PlayerRel::You),
                        ChooseZone::Graveyard(PlayerRel::You)
                    ]),
                    filter: &Filter::And(&[Filter::IsCommander, Filter::OwnedByYou]),
                    min: 0,
                    max: Amount::Fixed(0),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::Hand,
                    then: &[],
                    for_unchosen: &[]
                },
                Effect::ShuffleIntoLibrary {
                    who: PlayerRel::You,
                    hand: false,
                    graveyard: true
                }
            ]
        ),
    ],
);
