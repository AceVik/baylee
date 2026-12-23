//! Seal of the Guildpact — {5} — Artifact
//! Oracle: As this artifact enters, choose two colors.
//! Oracle: Each spell you cast costs {1} less to cast for each of the chosen colors it is.
//! Set: RVR #266 — Ravnica Remastered | Scryfall ID: 2707d84f-5ab1-46c6-8932-ec51cae14111 | Oracle ID: 9a2d60bc-3024-4a1b-ad74-81645fd227c4
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static OF_THE_FIRST: Filter = Filter::And(&[Filter::ControlledByYou, Filter::OfSourceChosenColor]);
static OF_THE_SECOND: Filter = Filter::And(&[
    Filter::ControlledByYou,
    Filter::Is(Trait::OfSourceSecondColor),
]);

card!(
    index = index::SEAL_OF_THE_GUILDPACT,
    oracle_id = "9a2d60bc-3024-4a1b-ad74-81645fd227c4",
    scryfall_id = "2707d84f-5ab1-46c6-8932-ec51cae14111",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Seal of the Guildpact",
        mana_cost = mana!("{5}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        static_ability!(OF_THE_FIRST, Modifier::SpellsCostLess(1)),
        static_ability!(OF_THE_SECOND, Modifier::SpellsCostLess(1)),
    ],
);
