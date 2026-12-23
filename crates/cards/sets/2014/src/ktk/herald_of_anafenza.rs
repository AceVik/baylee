//! Herald of Anafenza — {W} — Creature — Human Soldier
//! Oracle: Outlast {2}{W} ({2}{W}, {T}: Put a +1/+1 counter on this creature. Outlast only as a sorcery.)
//! Oracle: Whenever you activate this creature's outlast ability, create a 1/1 white Warrior creature token.
//! Set: KTK #12 — Khans of Tarkir | Scryfall ID: e8bf6ed4-48f3-419f-bafd-d1ee4d798482 | Oracle ID: 889d1056-4d3d-42f0-96f2-16529a4a94e3
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

card!(
    index = index::HERALD_OF_ANAFENZA,
    oracle_id = "889d1056-4d3d-42f0-96f2-16529a4a94e3",
    scryfall_id = "e8bf6ed4-48f3-419f-bafd-d1ee4d798482",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Herald of Anafenza",
        mana_cost = mana!("{W}"),
        types = TypeSet::CREATURE,
        subtypes = &[subtypes::creature::HUMAN, subtypes::creature::SOLDIER],
        power = Some(1),
        toughness = Some(2),
    ),],
    abilities = &[
        activated!(
            cost!("{2}{W}", TapSelf),
            &[Effect::AddCounterSource {
                kind: CounterKind::P1P1,
                amount: Amount::Fixed(1)
            }],
            timing = ActivationTiming::SorcerySpeed
        ),
        triggered!(
            Trigger::ActivatesKind {
                kind: ActivatedAbilityKind::Outlast,
                who: PlayerRel::You,
                filter: &Filter::This
            },
            &[Effect::CreateToken {
                token: &generated_tokens::WARRIOR_1_1_WHITE
            }]
        ),
    ],
);
