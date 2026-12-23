//! Outmaneuver — {X}{R} — Instant
//! Oracle: X target blocked creatures assign their combat damage this turn as though they weren't blocked.
//! Set: USG #205 — Urza's Saga | Scryfall ID: 4a5a69fa-71ff-4e4f-9406-7cfebccb3384 | Oracle ID: 42b44108-4a03-4333-bf5a-e42493f4d5e4
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::prelude::*;

static BLOCKED: Filter = Filter::And(&[Filter::CREATURE, Filter::Blocked]);

card!(
    index = index::OUTMANEUVER,
    oracle_id = "42b44108-4a03-4333-bf5a-e42493f4d5e4",
    scryfall_id = "4a5a69fa-71ff-4e4f-9406-7cfebccb3384",
    color_identity = ColorSet::from_slice(&[Color::Red]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Outmaneuver",
        mana_cost = mana!("{X}{R}"),
        types = TypeSet::INSTANT,
    ),],
    abilities = &[spell!(
        &[Effect::ModifyTargets {
            modifier: Modifier::Rule(StaticRule::InCombat(CombatRule::AssignsAsThoughUnblocked)),
            duration: Duration::UntilEndOfTurn,
        }],
        targets = Some(TargetReq::x_targets(TargetSpec::Object(&BLOCKED)))
    ),],
);
