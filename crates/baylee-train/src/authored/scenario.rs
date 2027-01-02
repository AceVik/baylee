//! Explicit starting conditions for offline preparation. No game is started here.

use super::Position;
use anyhow::{Result, ensure};
use baylee_core::preset::{BattlefieldSlot, GamePreset, ScenarioStartStep};
use baylee_train_ops::files::hex;
use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
use serde::{Deserialize, Deserializer, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::marker::PhantomData;

#[cfg(test)]
mod tests;

/// Wire format of a position with explicitly addressed starting permanents.
pub const FORMAT: &str = "sol_scenario_v1";

/// Identifies both the author's exact document and the resolved starting state.
/// This is not evidence that the first priority or any continuation is legal.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Identity {
    /// Explicit scenario format, independent of the engine rules revision.
    pub format: String,
    /// The requested first step, also present in the preset.
    #[serde(deserialize_with = "step")]
    pub start_step: ScenarioStartStep,
    /// SHA-256 of the entire unmodified document, including whitespace.
    pub position_sha256: String,
    /// SHA-256 of the compact JSON serialization of the complete validated preset.
    pub preset_sha256: String,
}

/// A validated preset and its matching identity, kept together and read-only.
#[derive(Debug)]
pub struct Prepared {
    name: String,
    preset: GamePreset,
    identity: Identity,
}

impl Prepared {
    /// Label from the source document, which is not stored in a game preset.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The exact preset used for the identity.
    #[must_use]
    pub fn preset(&self) -> &GamePreset {
        &self.preset
    }

    /// The input and resolved state to pin for a later independent check.
    #[must_use]
    pub fn identity(&self) -> &Identity {
        &self.identity
    }
}

// Derived structs also accept positional arrays. Require objects at every
// boundary and forward the map directly so duplicate keys remain visible.
struct Object<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
            type Value = Object<T>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON object")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(MapAccessDeserializer::new(map)).map(Object)
            }
        }

        deserializer.deserialize_map(ObjectVisitor(PhantomData))
    }
}

fn step<'de, D: Deserializer<'de>>(deserializer: D) -> Result<ScenarioStartStep, D::Error> {
    match String::deserialize(deserializer)?.as_str() {
        "first_main" => Ok(ScenarioStartStep::FirstMain),
        "combat_begin" => Ok(ScenarioStartStep::CombatBegin),
        _ => Err(serde::de::Error::custom(
            "expected first_main or combat_begin",
        )),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    format: String,
    #[serde(deserialize_with = "step")]
    start_step: ScenarioStartStep,
    position: Object<Position>,
    starting_tapped: Vec<Object<Slot>>,
    starting_summoning_sick: Vec<Object<Slot>>,
}

// The engine's BattlefieldSlot permits additional fields. Reject them here.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Slot {
    seat: usize,
    permanent: usize,
}

fn slots(field: &str, entries: Vec<Object<Slot>>) -> Result<Vec<BattlefieldSlot>> {
    let mut previous = None;
    entries
        .into_iter()
        .map(|Object(Slot { seat, permanent })| {
            // Order can affect setup timestamps. Never sort or deduplicate the input.
            let key = (seat, permanent);
            ensure!(
                previous.is_none_or(|last| last < key),
                "{field} must be strictly increasing by (seat, permanent) at {key:?}"
            );
            previous = Some(key);
            Ok(BattlefieldSlot { seat, permanent })
        })
        .collect()
}

/// Resolve a versioned offline document using the same preset builder as legacy
/// positions. The engine preset validator checks slots against the original boards.
///
/// # Errors
/// Rejects unknown formats, malformed fields, noncanonical slots and invalid presets.
pub fn parse(bytes: &[u8]) -> Result<Prepared> {
    let Object(doc): Object<Document> = serde_json::from_slice(bytes)?;
    ensure!(doc.format == FORMAT, "expected {FORMAT}");
    let preset = doc.position.0.preset_with_flags(
        doc.start_step,
        slots("starting_tapped", doc.starting_tapped)?,
        slots("starting_summoning_sick", doc.starting_summoning_sick)?,
    )?;
    let identity = Identity {
        format: doc.format,
        start_step: doc.start_step,
        position_sha256: hex(&Sha256::digest(bytes)),
        preset_sha256: hex(&Sha256::digest(serde_json::to_vec(&preset)?)),
    };
    Ok(Prepared {
        name: doc.position.0.name,
        preset,
        identity,
    })
}

/// Resolve the same input again and compare it with a separately pinned identity.
///
/// # Errors
/// Rejects invalid documents, malformed identity objects and any difference in
/// format, step, original document bytes or the resolved preset.
pub fn parse_bound(bytes: &[u8], binding: &[u8]) -> Result<Prepared> {
    let Object(expected): Object<Identity> = serde_json::from_slice(binding)?;
    let prepared = parse(bytes)?;
    ensure!(prepared.identity == expected, "scenario identity mismatch");
    Ok(prepared)
}
