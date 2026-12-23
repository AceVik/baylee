//! Invasion of Ravnica // Guildpact Paragon — {5} — Battle — Siege // Artifact Creature — Construct
//! Oracle: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
//! Oracle: When this Siege enters, exile target nonland permanent an opponent controls that isn't exactly two colors.
//! Oracle: Whenever you cast a spell that's exactly two colors, look at the top six cards of your library. You may reveal a card that's exactly two colors from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
//! Set: MOM #1 — March of the Machine | Scryfall ID: 73f8fc4f-2f36-4932-8d04-3c2651c116dc | Oracle ID: 78da7a38-0f08-4371-bda3-38f079f7724d
//! Face: Invasion of Ravnica — {5} — Battle — Siege
//! Face: Guildpact Paragon —  — Artifact Creature — Construct
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;
use baylee_core::generated::subtypes;

const fn any_of(colors: &[Color]) -> Filter {
    Filter::HasColor(ColorSet::from_slice(colors))
}

/// Exactly two colors: one of the ten pairs and none of the other three.
const TWO_COLORS: Filter = Filter::Or(&[
    Filter::And(&[
        WHITE,
        BLUE,
        Filter::Not(&any_of(&[Color::Black, Color::Red, Color::Green])),
    ]),
    Filter::And(&[
        WHITE,
        BLACK,
        Filter::Not(&any_of(&[Color::Blue, Color::Red, Color::Green])),
    ]),
    Filter::And(&[
        WHITE,
        RED,
        Filter::Not(&any_of(&[Color::Blue, Color::Black, Color::Green])),
    ]),
    Filter::And(&[
        WHITE,
        GREEN,
        Filter::Not(&any_of(&[Color::Blue, Color::Black, Color::Red])),
    ]),
    Filter::And(&[
        BLUE,
        BLACK,
        Filter::Not(&any_of(&[Color::White, Color::Red, Color::Green])),
    ]),
    Filter::And(&[
        BLUE,
        RED,
        Filter::Not(&any_of(&[Color::White, Color::Black, Color::Green])),
    ]),
    Filter::And(&[
        BLUE,
        GREEN,
        Filter::Not(&any_of(&[Color::White, Color::Black, Color::Red])),
    ]),
    Filter::And(&[
        BLACK,
        RED,
        Filter::Not(&any_of(&[Color::White, Color::Blue, Color::Green])),
    ]),
    Filter::And(&[
        BLACK,
        GREEN,
        Filter::Not(&any_of(&[Color::White, Color::Blue, Color::Red])),
    ]),
    Filter::And(&[
        RED,
        GREEN,
        Filter::Not(&any_of(&[Color::White, Color::Blue, Color::Black])),
    ]),
]);

const WHITE: Filter = any_of(&[Color::White]);
const BLUE: Filter = any_of(&[Color::Blue]);
const BLACK: Filter = any_of(&[Color::Black]);
const RED: Filter = any_of(&[Color::Red]);
const GREEN: Filter = any_of(&[Color::Green]);

static NOT_TWO_COLORS: Filter = Filter::And(&[
    Filter::NONLAND,
    Filter::ControlledByOpponent,
    Filter::Not(&TWO_COLORS),
]);

static YOUR_TWO_COLOR_SPELL: Filter = Filter::And(&[TWO_COLORS, Filter::ControlledByYou]);

card!(
    index = index::INVASION_OF_RAVNICA,
    oracle_id = "78da7a38-0f08-4371-bda3-38f079f7724d",
    scryfall_id = "73f8fc4f-2f36-4932-8d04-3c2651c116dc",
    coverage = Coverage::Implemented,
    faces = &[
        face!(
            name = "Invasion of Ravnica",
            mana_cost = mana!("{5}"),
            types = TypeSet::BATTLE,
            subtypes = &[subtypes::battle::SIEGE],
            defense = Some(4),
            abilities = &[triggered!(
                Trigger::ETB,
                &[Effect::exile(TargetSpec::Object(&NOT_TWO_COLORS))],
                targets = Some(TargetReq::one(TargetSpec::Object(&NOT_TWO_COLORS)))
            ),],
        ),
        face!(
            name = "Guildpact Paragon",
            types = TypeSet::ARTIFACT.union(TypeSet::CREATURE),
            subtypes = &[subtypes::creature::CONSTRUCT],
            power = Some(5),
            toughness = Some(5),
            castable_from_hand = false,
            abilities = &[triggered!(
                Trigger::SpellCast(&YOUR_TWO_COLOR_SPELL),
                &[Effect::LookAtTopFind {
                    found: Find::HAND,
                    count: 6,
                    filter: &TWO_COLORS,
                    random: true
                }]
            ),],
        ),
    ],
);
