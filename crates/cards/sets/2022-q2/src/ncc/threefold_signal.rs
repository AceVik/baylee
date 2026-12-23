//! Threefold Signal — {3} — Artifact
//! Oracle: When this artifact enters, scry 3.
//! Oracle: Each spell you cast that's exactly three colors has replicate {3}. (When you cast it, copy it for each time you paid its replicate cost. You may choose new targets for the copies. A copy of a permanent spell becomes a token.)
//! Set: NCC #93 — New Capenna Commander | Scryfall ID: 3296b4ef-1c4a-4048-b7ce-44424fb3ff7d | Oracle ID: bc48da27-77e0-440f-b47b-4bdea3c3cc5e
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

const W: ColorSet = ColorSet::from_slice(&[Color::White]);
const U: ColorSet = ColorSet::from_slice(&[Color::Blue]);
const B: ColorSet = ColorSet::from_slice(&[Color::Black]);
const R: ColorSet = ColorSet::from_slice(&[Color::Red]);
const G: ColorSet = ColorSet::from_slice(&[Color::Green]);

/// The filter for a spell that has these three colors and not those two.
macro_rules! three {
    ($a:expr, $b:expr, $c:expr; not $d:expr, $e:expr) => {
        Filter::And(&[
            Filter::HasColor($a),
            Filter::HasColor($b),
            Filter::HasColor($c),
            Filter::Not(&Filter::HasColor($d)),
            Filter::Not(&Filter::HasColor($e)),
        ])
    };
}

/// "Exactly three colors": each of the ten sets of three.
static THREE_COLORS: Filter = Filter::Or(&[
    three!(W, U, B; not R, G),
    three!(W, U, R; not B, G),
    three!(W, U, G; not B, R),
    three!(W, B, R; not U, G),
    three!(W, B, G; not U, R),
    three!(W, R, G; not U, B),
    three!(U, B, R; not W, G),
    three!(U, B, G; not W, R),
    three!(U, R, G; not W, B),
    three!(B, R, G; not W, U),
]);

/// "Each spell you cast that's exactly three colors".
static YOUR_THREE_COLOR_SPELL: Filter = Filter::And(&[
    Filter::InZone(ZoneRef::Stack),
    Filter::ControlledByYou,
    Filter::WasCast,
    THREE_COLORS,
]);

card!(
    index = index::THREEFOLD_SIGNAL,
    oracle_id = "bc48da27-77e0-440f-b47b-4bdea3c3cc5e",
    scryfall_id = "3296b4ef-1c4a-4048-b7ce-44424fb3ff7d",
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Threefold Signal",
        mana_cost = mana!("{3}"),
        types = TypeSet::ARTIFACT,
    ),],
    abilities = &[
        triggered!(Trigger::ETB(Filter::This), &[Effect::scry(3)]),
        static_ability!(
            YOUR_THREE_COLOR_SPELL,
            Modifier::GrantReplicate(mana!("{3}"))
        ),
    ],
);
