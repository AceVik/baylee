//! Everlasting Torment — {2}{B/R} — Enchantment
//! Oracle: Players can't gain life.
//! Oracle: Damage can't be prevented.
//! Oracle: All damage is dealt as though its source had wither. (A source with wither deals damage to creatures in the form of -1/-1 counters.)
//! Set: ECC #121 — Lorwyn Eclipsed Commander | Scryfall ID: a1e79115-bb2d-4455-b6dc-aaf2d0e26c60 | Oracle ID: de41081e-713c-4005-90f7-65d9426208f1
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::EVERLASTING_TORMENT,
    oracle_id = "de41081e-713c-4005-90f7-65d9426208f1",
    scryfall_id = "a1e79115-bb2d-4455-b6dc-aaf2d0e26c60",
    color_identity = ColorSet::from_slice(&[Color::Black, Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Everlasting Torment",
        mana_cost = mana!("{2}{B/R}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(
            Filter::Any,
            Modifier::PlayersCantGainLife(PlayerRel::EachPlayer)
        ),
        static_ability!(Filter::Any, Modifier::DamageCantBePrevented),
        static_ability!(
            Filter::Any,
            Modifier::Rule(StaticRule::Damage(DamageRule::EveryDamageAsThoughWither))
        ),
    ],
);
