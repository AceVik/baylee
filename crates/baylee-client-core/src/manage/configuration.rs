//! Effective configuration. Hidden values are already masked on the server.
use serde::Deserialize;

/// Configuration as rows and as a single TOML document.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Configuration {
    /// One row per setting.
    pub rows: Vec<Setting>,
    /// The same public values as TOML.
    pub toml: String,
}

/// One setting.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Setting {
    /// Variable or database key.
    pub name: String,
    /// Effective value or presence alone.
    pub value: String,
    /// What decides this value.
    pub source: String,
    /// Fallback without an override.
    pub default: String,
    /// What it controls.
    pub description: String,
    /// Only presence is visible.
    pub masked: bool,
}
