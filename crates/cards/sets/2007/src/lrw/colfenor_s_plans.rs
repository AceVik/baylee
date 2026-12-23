//! Colfenor's Plans — {2}{B}{B} — Enchantment
//! Oracle: When this enchantment enters, exile the top seven cards of your library face down.
//! Oracle: You may look at the cards exiled with this enchantment, and you may play lands and cast spells from among those cards.
//! Oracle: Skip your draw step.
//! Oracle: You can't cast more than one spell each turn.
//! Set: LRW #106 — Lorwyn | Scryfall ID: f8d06368-d226-4089-84d4-950a3ebdfb15 | Oracle ID: ad786230-4045-46af-bc89-078d45891e5b
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::COLFENOR_S_PLANS,
    oracle_id = "ad786230-4045-46af-bc89-078d45891e5b",
    scryfall_id = "f8d06368-d226-4089-84d4-950a3ebdfb15",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Colfenor's Plans",
        mana_cost = mana!("{2}{B}{B}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::ExileFaceDown {
                cards: HiddenCards::Top {
                    library: PlayerRel::You,
                    count: Amount::Fixed(7)
                },
                seen_by: HiddenSight::ControllerOfThis
            }]
        ),
        static_ability!(
            Filter::Any,
            Modifier::MayCastWithAltCost {
                who: PlayerRel::You,
                zones: AltCastZones::LinkedExile,
                grant_zone_permission: true,
                allow_lands: true,
                with_flash: false,
                max_mana_value: None,
                once_per_turn: false,
                price: AltCastPrice::Normal
            }
        ),
        static_ability!(
            Filter::Any,
            Modifier::SkipDrawStep {
                who: PlayerRel::You
            }
        ),
        static_ability!(
            Filter::Any,
            Modifier::SpellCastLimitPerTurn {
                who: PlayerRel::You,
                limit: 1
            }
        ),
    ],
);
