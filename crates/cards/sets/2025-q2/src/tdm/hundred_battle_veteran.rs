//! Hundred-Battle Veteran — {3}{B} — Creature — Zombie Warrior
//! Oracle: As long as there are three or more different kinds of counters among creatures you control, this creature gets +2/+4.
//! Oracle: You may cast this card from your graveyard. If you do, it enters with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
//! Set: TDM #82 — Tarkir: Dragonstorm | Scryfall ID: e53adf93-2db5-4087-a2dc-c8f53401d700 | Oracle ID: 9ed6aa5b-4369-42f7-9853-aae1ac9b17e2
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HUNDRED_BATTLE_VETERAN,
    oracle_id = "9ed6aa5b-4369-42f7-9853-aae1ac9b17e2",
    scryfall_id = "e53adf93-2db5-4087-a2dc-c8f53401d700",
    color_identity = ColorSet::from_slice(&[Color::Black]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Hundred-Battle Veteran",
        mana_cost = mana!("{3}{B}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::ZOMBIE, subtypes::creature::WARRIOR],
        power = Some(4),
        toughness = Some(2),
    ),],
    abilities = &[
        static_ability!(
            Filter::This,
            Modifier::ModifyPT(2, 4),
            condition = Some(Condition::AmountAtLeast(
                Amount::CounterKindsAmong(&Filter::YOUR_CREATURE),
                3
            ))
        ),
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
