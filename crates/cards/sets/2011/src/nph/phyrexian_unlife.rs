//! Phyrexian Unlife — {2}{W} — Enchantment
//! Oracle: You don't lose the game for having 0 or less life.
//! Oracle: As long as you have 0 or less life, all damage is dealt to you as though its source had infect. (Damage is dealt to you in the form of poison counters.)
//! Set: NPH #18 — New Phyrexia | Scryfall ID: b4a1e16a-39f0-47ab-aba8-73e82ba9ab18 | Oracle ID: 6598d988-d60e-4441-88b6-8d0995c4675a
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

card!(
    index = index::PHYREXIAN_UNLIFE,
    oracle_id = "6598d988-d60e-4441-88b6-8d0995c4675a",
    scryfall_id = "b4a1e16a-39f0-47ab-aba8-73e82ba9ab18",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Phyrexian Unlife",
        mana_cost = mana!("{2}{W}"),
        types = TypeSet::ENCHANTMENT,
    ),],
    abilities = &[
        static_ability!(
            Filter::Any,
            Modifier::NoLossForZeroLife {
                who: PlayerRel::You
            }
        ),
        static_ability!(
            Filter::Any,
            Modifier::Rule(StaticRule::Damage(DamageRule::ToYouAsThoughInfect)),
            condition = Some(Condition::LifeAtMost(0))
        ),
    ],
);
