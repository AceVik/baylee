//! Kraken of the Straits before the revision 9 correction. `COMPAT(rules_revision 9)`

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

static BLOCKER1: Filter = Filter::And(&[
    Filter::CREATURE,
    Filter::PowerAtMostAmount(&Amount::CountOf {
        filter: &Filter::And(&[
            Filter::HasSubtype(subtypes::land::ISLAND),
            Filter::ControlledByYou,
        ]),
        zone: ZoneSel::Battlefield,
    }),
]);

card!(
    index = index::KRAKEN_OF_THE_STRAITS,
    oracle_id = "c282581f-3d77-47ce-ac92-ed6217754e38",
    scryfall_id = "12ae69b3-afa5-4763-a0c8-c3d9d96f6ddc",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Generated,
    faces = &[face!(
        name = "Kraken of the Straits",
        mana_cost = mana!("{5}{U}{U}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::KRAKEN],
        power = Some(6),
        toughness = Some(6),
    ),],
    abilities = &[static_ability!(
        Filter::And(&[Filter::CREATURE, Filter::This]),
        Modifier::CantBeBlockedBy(&BLOCKER1)
    ),],
);
