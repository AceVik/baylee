//! Chromatic Orrery — {7} — Legendary Artifact
//! Oracle: You may spend mana as though it were mana of any color.
//! Oracle: {T}: Add {C}{C}{C}{C}{C}.
//! Oracle: {5}, {T}: Draw a card for each color among permanents you control.
//! Set: M21 #228 — Core Set 2021 | Scryfall ID: 3af78d76-ad5c-44ba-880d-b834bcde5398 | Oracle ID: 95c3976c-33f3-490b-bfd3-7f1af2fe0416
// IMPLEMENTED

use baylee_cards_dsl::prelude::*;

card!(
    index = index::CHROMATIC_ORRERY,
    oracle_id = "95c3976c-33f3-490b-bfd3-7f1af2fe0416",
    scryfall_id = "3af78d76-ad5c-44ba-880d-b834bcde5398",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Chromatic Orrery",
        mana_cost = mana!("{7}"),
        types = TypeSet::ARTIFACT,
        supertypes = SupertypeSet::LEGENDARY,
    ),],
    abilities = &[
        static_ability!(Filter::Any, Modifier::SpendManaAsAnyColor),
        mana_ability!(&[Effect::mana(ManaColor::Colorless, 5)]),
        activated!(
            cost!("{5}", TapSelf),
            &[Effect::DrawCards {
                amount: Amount::DistinctColorsAmong(&Filter::ControlledByYou)
            }]
        ),
    ],
);
