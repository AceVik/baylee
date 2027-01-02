//! Storied Veteran — {B} — Creature — Klingon Advisor
//! Oracle: This creature can't block.
//! Oracle: You may cast this card from your graveyard. If you do, it enters with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
//! Set: TRK #129 — Star Trek | Scryfall ID: 3b80995c-8e9a-4a9c-8854-59439a58166f | Oracle ID: b1012ac3-77f8-4384-b947-84c094d6b59e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::STORIED_VETERAN,
    oracle_id = "b1012ac3-77f8-4384-b947-84c094d6b59e",
    scryfall_id = "3b80995c-8e9a-4a9c-8854-59439a58166f",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Storied Veteran",
        mana_cost = mana!("{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::KLINGON, subtypes::creature::ADVISOR],
        power = Some(2),
        toughness = Some(1),
    ),],
    abilities = &[
        static_ability!(Filter::This, Modifier::AddKeyword(KeywordSet::CANT_BLOCK)),
        static_ability!(
            Filter::This,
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
                rider: ZonePlayCastRider::EntryFinality,
                your_turn_only: false,
                as_sorcery_only: false,
                mana_cost_must_contain: None
            }),
            zone = ZoneRef::Graveyard
        ),
    ],
);
