//! Project separately admitted, versioned scenarios without widening legacy pins.

use super::{Assignment, Binding, Evidence};
use anyhow::{Result, ensure};
use serde::de::{MapAccess, Visitor, value::MapAccessDeserializer};
use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;
use std::marker::PhantomData;

#[cfg(test)]
mod tests;

/// Wire format shared by the authored scenario and its ordered export pins.
pub const FORMAT: &str = "sol_scenario_v1";

/// Require a JSON object even when the derived struct decoder accepts arrays.
/// Forwarding the map directly preserves duplicate keys for the inner decoder.
pub struct Object<T>(pub T);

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

/// One versioned row, kept separate from the legacy opening array.
#[derive(Serialize)]
pub struct ScenarioBinding {
    /// Scenario format agreed by the assignment, final slot and both proofs.
    pub format: String,
    /// Start, observation and continuation pins in the approved order.
    pub opening: Binding,
}

impl<'de> Deserialize<'de> for ScenarioBinding {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            format: String,
            opening: Object<Binding>,
        }

        let Object(wire) = Object::<Wire>::deserialize(deserializer)?;
        let row = Self {
            format: wire.format,
            opening: wire.opening.0,
        };
        row.validate().map_err(serde::de::Error::custom)?;
        Ok(row)
    }
}

impl ScenarioBinding {
    /// Check the version and the complete opening row.
    ///
    /// # Errors
    /// Rejects unsupported versions, unknown splits and malformed digests.
    pub fn validate(&self) -> Result<()> {
        ensure!(self.format == FORMAT, "expected {FORMAT}");
        self.opening.validate()
    }
}

/// Independently approved assignment and expected starting state.
#[derive(Clone, Copy)]
pub struct Approved<'a> {
    /// Original ordered registration.
    pub assignment: Assignment<'a>,
    /// Version in the approved registration.
    pub format: &'a str,
    /// Complete resolved preset from the approved registration.
    pub preset_sha256: &'a str,
}

/// Additional pins taken separately from the slot and the two verified records.
#[derive(Clone, Copy)]
pub struct ScenarioEvidence<'a> {
    /// Final slot, both proofs, first divergence and continuation digests.
    pub evidence: Evidence<'a>,
    /// Version in the final slot.
    pub slot_format: &'a str,
    /// Complete resolved preset in the final slot.
    pub slot_preset_sha256: &'a str,
    /// Version observed at the opening.
    pub opening_format: &'a str,
    /// Version observed during replay.
    pub replay_format: &'a str,
}

/// Check version and preset against the independent order before projecting
/// the same rows through all of [`super::project`]'s checks.
///
/// # Errors
/// Rejects any inconsistent row or incomplete selection. Never grants admission.
pub fn project(
    approved: &[Approved<'_>],
    evidence: &[ScenarioEvidence<'_>],
) -> Result<Vec<ScenarioBinding>> {
    for (index, (order, row)) in approved.iter().zip(evidence).enumerate() {
        ensure!(
            order.format == FORMAT
                && row.slot_format == order.format
                && row.opening_format == order.format
                && row.replay_format == order.format
                && row.slot_preset_sha256 == order.preset_sha256
                && row.evidence.opening.preset_sha256 == order.preset_sha256,
            "scenario format or preset changed at row {index}"
        );
    }
    // Keep both lengths intact. The common checks require the entire selection
    // and compare the replay preset to the opening preset.
    let order: Vec<_> = approved.iter().map(|row| row.assignment).collect();
    let proofs: Vec<_> = evidence.iter().map(|row| row.evidence).collect();
    Ok(super::project(&order, &proofs)?
        .into_iter()
        .map(|opening| ScenarioBinding {
            format: FORMAT.to_owned(),
            opening,
        })
        .collect())
}
