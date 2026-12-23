//! Sovereign Okinec Ahau — {2}{G}{W} — Legendary Creature — Cat Noble
//! Oracle: Ward {2}
//! Oracle: Whenever Sovereign Okinec Ahau attacks, for each creature you control with power greater than that creature's base power, put a number of +1/+1 counters on that creature equal to the difference.
//! Set: LCI #240 — The Lost Caverns of Ixalan | Scryfall ID: 70c75aa7-e2f9-4a69-8086-c982019ca714 | Oracle ID: 087b2490-e415-44e2-a674-3b5619a0fad5
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::SOVEREIGN_OKINEC_AHAU,
    oracle_id = "087b2490-e415-44e2-a674-3b5619a0fad5",
    scryfall_id = "70c75aa7-e2f9-4a69-8086-c982019ca714",
    color_identity = ColorSet::from_slice(&[Color::White, Color::Green]),
    commander = CommanderRule::Legendary,
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Sovereign Okinec Ahau",
        mana_cost = mana!("{2}{G}{W}"),
        types = TypeSet::CREATURE,
        supertypes = SupertypeSet::LEGENDARY,
        subtypes = &[subtypes::creature::CAT, subtypes::creature::NOBLE],
        power = Some(3),
        toughness = Some(4),
    ),],
    abilities = &[
        AbilityDef::Ward { mana: 2 },
        triggered!(
            Trigger::Attacks(&Filter::This),
            &[Effect::PutCountersByOwnNumber {
                on: CountersOn::Each(&Filter::YOUR_CREATURE),
                kind: CounterKind::P1P1,
                number: OwnNumber::PowerAboveBase
            }]
        ),
    ],
);
