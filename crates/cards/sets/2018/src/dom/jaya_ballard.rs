//! Jaya Ballard — {2}{R}{R}{R} — Legendary Planeswalker — Jaya
//! Oracle: +1: Add {R}{R}{R}. Spend this mana only to cast instant or sorcery spells.
//! Oracle: +1: Discard up to three cards, then draw that many cards.
//! Oracle: −8: You get an emblem with "You may cast instant and sorcery spells from your graveyard. If a spell cast this way would be put into your graveyard, exile it instead."
//! Set: C21 #175 — Commander 2021 | Scryfall ID: 85169934-1033-49d7-8d42-45e982077a23 | Oracle ID: a56c5ca5-70eb-4d5f-8116-2acbe5f5a3cb
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::JAYA_BALLARD,
    oracle_id = "a56c5ca5-70eb-4d5f-8116-2acbe5f5a3cb",
    scryfall_id = "85169934-1033-49d7-8d42-45e982077a23",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Jaya Ballard",
        mana_cost = mana!("{2}{R}{R}{R}"),
        types = TypeSet::PLANESWALKER,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::planeswalker::JAYA],
        loyalty = Some(5),
    ),],
    abilities = &[
        loyalty!(
            1,
            &[Effect::mana(ManaColor::Red, 3)
                .restricted(&Filter::INSTANT_OR_SORCERY, SpendRider::None)]
        ),
        loyalty!(1, &[Effect::DiscardUpToThenDraw { count: 3 }]),
        loyalty!(
            -8,
            &[Effect::CreateEmblem {
                abilities: &[static_ability!(
                    Filter::And(&[Filter::INSTANT_OR_SORCERY, Filter::OwnedByYou]),
                    Modifier::ZonePlayGrant(ZonePlayGrant {
                        who: PlayerRel::You,
                        zones: AltCastZones::Zones(&[ZoneRef::Graveyard]),
                        grant_zone_permission: true,
                        allow_lands: false,
                        with_flash: false,
                        max_mana_value: None,
                        once_per_turn: false,
                        price: AltCastPrice::Normal,
                        mana_spending: ZonePlayManaSpending::Exact,
                        rider: ZonePlayCastRider::ExileInsteadOfGraveyard,
                        your_turn_only: false,
                        as_sorcery_only: false,
                        mana_cost_must_contain: None
                    })
                )]
            }]
        ),
    ],
);
