//! Crown of Convergence — {2} — Artifact
//! Oracle: Play with the top card of your library revealed.
//! Oracle: As long as the top card of your library is a creature card, creatures you control that share a color with that card get +1/+1.
//! Oracle: {G}{W}: Put the top card of your library on the bottom of your library.
//! Set: RAV #258 — Ravnica: City of Guilds | Scryfall ID: c1b9f8c8-2927-4746-a540-dd3853b9a00e | Oracle ID: 316c265b-67e2-48b3-aac8-07a898dbb20f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

const OF_ITS_COLORS: Filter = Filter::And(&[
    Filter::YOUR_CREATURE,
    Filter::Shares(Shared::Color, SharedWith::TopOfYourLibrary),
]);
/// Nothing is taken: the card only goes to the bottom.
static NOTHING: Filter = Filter::Not(&Filter::Any);

card!(
    index = index::CROWN_OF_CONVERGENCE,
    oracle_id = "316c265b-67e2-48b3-aac8-07a898dbb20f",
    scryfall_id = "c1b9f8c8-2927-4746-a540-dd3853b9a00e",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Crown of Convergence",
        mana_cost = mana!("{2}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        static_ability!(Filter::Any, Modifier::RevealLibraryTop),
        static_ability!(
            OF_ITS_COLORS,
            Modifier::ModifyPT(1, 1),
            condition = Some(Condition::TopCardOfYourLibrary(&Filter::CREATURE))
        ),
        activated!(
            cost!("{G}{W}"),
            &[Effect::LookAtTopFind {
                found: Find::HAND,
                count: 1,
                filter: &NOTHING,
                random: true
            }]
        ),
    ],
);
