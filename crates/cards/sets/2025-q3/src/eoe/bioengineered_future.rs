//! Bioengineered Future — {1}{G}{G} — Enchantment
//! Oracle: When this enchantment enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
//! Oracle: Each creature you control enters with an additional +1/+1 counter on it for each land that entered the battlefield under your control this turn.
//! Set: EOE #172 — Edge of Eternities | Scryfall ID: 800ee479-c1dc-4dd0-9b98-436c78997958 | Oracle ID: 6fa78914-85b3-46fd-977a-0e5b4d29eca4
// IMPLEMENTED — written by hand from the Oracle text.

use crate::generated_tokens;
use baylee_cards_dsl::prelude::*;

static LANDS_THIS_TURN: Amount = Amount::EnteredThisTurn {
    filter: &Filter::LAND,
    from: None,
    to: ZoneRef::Battlefield,
    owner_or_ctrl: PlayerRel::You,
    exclude_source: false,
};

card!(
    index = index::BIOENGINEERED_FUTURE,
    oracle_id = "6fa78914-85b3-46fd-977a-0e5b4d29eca4",
    scryfall_id = "800ee479-c1dc-4dd0-9b98-436c78997958",
    color_identity = ColorSet::from_slice(&[Color::Green]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Bioengineered Future",
        mana_cost = mana!("{1}{G}{G}"),
        types = TypeSet::ENCHANTMENT
    )],
    abilities = &[
        triggered!(
            Trigger::ETB,
            &[Effect::CreateToken {
                token: &generated_tokens::LANDER_A23CC7A72
            }]
        ),
        static_ability!(
            Filter::YOUR_CREATURE,
            Modifier::AdditionalCounterOnEntryByCount {
                kind: CounterKind::P1P1,
                count: PtCount::Of(&LANDS_THIS_TURN)
            }
        )
    ],
);
