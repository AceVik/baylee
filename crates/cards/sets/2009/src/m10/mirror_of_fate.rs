//! Mirror of Fate — {5} — Artifact
//! Oracle: {T}, Sacrifice this artifact: Choose up to seven face-up exiled cards you own. Exile all the cards from your library, then put the chosen cards on top of your library.
//! Set: M10 #215 — Magic 2010 | Scryfall ID: 08b480c8-d899-4e63-b0e2-f4bec3a3ca4f | Oracle ID: 38ffe614-e8f7-4625-b921-9409e7e7ee5b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::MIRROR_OF_FATE,
    oracle_id = "38ffe614-e8f7-4625-b921-9409e7e7ee5b",
    scryfall_id = "08b480c8-d899-4e63-b0e2-f4bec3a3ca4f",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Mirror of Fate",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[activated!(
        cost!(TapSelf, SacrificeSelf),
        &[Effect::CaptureAffected {
            first: &[Effect::ChooseCardEx {
                chooser: PlayerRel::You,
                zone: ChooseZone::Exile(PlayerRel::You),
                filter: &Filter::Not(&Filter::FaceDown),
                min: 0,
                max: Amount::Fixed(7),
                reveal_chosen: false,
                movement: ChooseMove::None,
                not_chosen_movement: ChooseMove::None,
                then: &[],
                for_unchosen: &[]
            }],
            then: &[
                Effect::ExileTop {
                    who: PlayerRel::You,
                    count: Amount::LibrarySize(PlayerRel::You)
                },
                // Nobody chooses here: every chosen card goes on top, and then
                // its owner puts them in order (the library holds nothing else).
                Effect::ChooseCardEx {
                    chooser: PlayerRel::You,
                    zone: ChooseZone::Remembered,
                    filter: &Filter::Any,
                    min: 0,
                    max: Amount::Fixed(0),
                    reveal_chosen: false,
                    movement: ChooseMove::None,
                    not_chosen_movement: ChooseMove::TopOfLibrary,
                    then: &[],
                    for_unchosen: &[]
                },
                Effect::ReorderTopLibrary { count: 7 }
            ]
        }]
    ),],
);
