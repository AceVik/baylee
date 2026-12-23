//! Quarantine Field — {X}{X}{W}{W} — Enchantment
//! Oracle: This enchantment enters with X isolation counters on it.
//! Oracle: When this enchantment enters, for each isolation counter on it, exile up to one target nonland permanent an opponent controls until this enchantment leaves the battlefield.
//! Set: BFZ #43 — Battle for Zendikar | Scryfall ID: 30c525ab-08d5-4d29-aef1-01b0c75ee8d9 | Oracle ID: f8b07b1a-f9fb-427d-a5c8-b65a01f7b079
// IMPLEMENTED — written by hand from the Oracle text.

use baylee_cards_dsl::counters;
use baylee_cards_dsl::prelude::*;

static NONLAND_OPPONENTS: Filter = Filter::And(&[Filter::NONLAND, Filter::ControlledByOpponent]);

card!(
    index = index::QUARANTINE_FIELD,
    oracle_id = "f8b07b1a-f9fb-427d-a5c8-b65a01f7b079",
    scryfall_id = "30c525ab-08d5-4d29-aef1-01b0c75ee8d9",
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    faces = &[face!(
        name = "Quarantine Field",
        mana_cost = mana!("{X}{X}{W}{W}"),
        types = TypeSet::ENCHANTMENT,
        enter_modifiers = &[EnterModifier::WithCounters {
            kind: counters::ISOLATION,
            amount: Amount::X
        }],
    ),],
    abilities = &[triggered!(
        Trigger::ETB,
        &[Effect::ExileLinked {
            target: TargetSpec::Object(&NONLAND_OPPONENTS),
            until: Some(ExileUntil::SourceLeavesBattlefield)
        }],
        targets = Some(TargetReq::up_to_amount(
            TargetSpec::Object(&NONLAND_OPPONENTS),
            &Amount::CountersOnSource(counters::ISOLATION)
        ))
    ),],
);
