//! Aether Gust — {1}{U} — Instant
//! Oracle: Choose target spell or permanent that's red or green. Its owner puts it on their choice of the top or bottom of their library.
//! Set: M20 #42 — Core Set 2020 | Scryfall ID: 783da808-6698-4e55-9fac-430a6effe2b1 | Oracle ID: ecf1e378-d6bc-4ee0-800e-eb8a955d781f
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static RED_OR_GREEN: Filter = Filter::HasColor(ColorSet::from_slice(&[Color::Red, Color::Green]));

card!(
    index = index::AETHER_GUST,
    oracle_id = "ecf1e378-d6bc-4ee0-800e-eb8a955d781f",
    scryfall_id = "783da808-6698-4e55-9fac-430a6effe2b1",
    color_identity = ColorSet::from_slice(&[Color::Blue]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Aether Gust",
        mana_cost = mana!("{1}{U}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::OwnerPutsOnTopOrBottom {
            target: TargetSpec::StackOrBattlefield(&RED_OR_GREEN)
        }],
        targets = Some(TargetReq::one(TargetSpec::StackOrBattlefield(
            &RED_OR_GREEN
        )))
    ),],
);
