//! Agent's Toolkit — {1}{G}{U} — Artifact — Clue
//! Oracle: This artifact enters with a +1/+1 counter, a flying counter, a deathtouch counter, and a shield counter on it. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
//! Oracle: Whenever a creature you control enters, you may move a counter from this artifact onto that creature.
//! Oracle: {2}, Sacrifice this artifact: Draw a card.
//! Set: NCC #66 — New Capenna Commander | Scryfall ID: 64cbb81d-3444-4491-963f-8ce9a9430788 | Oracle ID: a87abe7a-fee9-45fd-b3d8-896e43ed6b3c
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const fn one(kind: CounterKind) -> EnterModifier {
    EnterModifier::WithCounters {
        kind,
        amount: Amount::Fixed(1),
    }
}

card!(
    index = index::AGENT_S_TOOLKIT,
    oracle_id = "a87abe7a-fee9-45fd-b3d8-896e43ed6b3c",
    scryfall_id = "64cbb81d-3444-4491-963f-8ce9a9430788",
    color_identity = ColorSet::from_slice(&[Color::Green, Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Agent's Toolkit",
        mana_cost = mana!("{1}{G}{U}"),
        types = TypeSet::ARTIFACT,
        subtypes = &[subtypes::artifact::CLUE],
        enter_modifiers = &[
            one(CounterKind::P1P1),
            one(CounterKind::Flying),
            one(CounterKind::Deathtouch),
            one(CounterKind::Shield)
        ],
    ),],
    abilities = &[
        triggered!(
            Trigger::EntersBattlefield(&Filter::YOUR_CREATURE),
            &[Effect::MayDo {
                effects: &[Effect::MoveCounters {
                    from: MoveCounterSource::Source,
                    to: MoveCounterDest::EventObject,
                    kind: None,
                    count: MoveCounterCount::Exact(1)
                }]
            }]
        ),
        activated!(cost!("{2}", SacrificeSelf), &[Effect::draw(1)]),
    ],
);
