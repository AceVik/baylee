//! Comparing two adjacent periods in UTC.
use serde::Deserialize;

/// JSON counterpart of the statistics CSV.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Counts {
    /// First day, inclusive.
    pub from: String,
    /// Last day, inclusive.
    pub until: String,
    /// First day of comparison.
    pub before_from: String,
    /// Last day of comparison.
    pub before_until: String,
    /// Minimum number of decks before a card can appear.
    pub listed_from: u64,
    /// Guests who became accounts, where known.
    pub conversions: Option<u64>,
    /// The result reached its bound.
    pub more: bool,
    /// Both periods.
    pub rows: Vec<Row>,
}

/// A count with its optional denominator and averages.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Row {
    /// False in the earlier period.
    pub current: bool,
    /// What is counted.
    pub series: String,
    /// UTC day or first day of a week.
    pub day: Option<String>,
    /// Which group.
    pub label: String,
    /// Count.
    pub n: u64,
    /// For returns, those who had time to come back.
    pub eligible: Option<u64>,
    /// Average length in seconds.
    pub seconds: Option<f64>,
    /// Average final turn.
    pub turns: Option<f64>,
}
