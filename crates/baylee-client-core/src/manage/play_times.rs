//! When people play and who comes: `GET /manage/statistics/people`.

use serde::Deserialize;

use super::sums::Compared;

/// `GET /manage/statistics/people`: the hours people play at, and how many came,
/// came back and stay away. Counts only.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct People {
    /// The gateway's clock when it counted.
    pub at: String,
    /// How many days it covers.
    pub days: u16,
    /// Games begun with a person at the table: seven rows from Monday to Sunday
    /// with a number for each hour of the day, all in UTC.
    pub hours: Vec<Vec<u64>>,
    /// The same in the period before.
    pub hours_before: Vec<Vec<u64>>,
    /// Different accounts that played. Who sat in a ranked chair is known to
    /// Baylee Central alone and not among them.
    pub players: Compared,
    /// Accounts made; guests are not among them.
    pub newcomers: Compared,
    /// Guests made that are still there: one that is not used is removed.
    pub guests: Compared,
    /// How often an account, no guest, was here again that had not been for more than 14
    /// days; none while it is not counted yet.
    pub back: Option<Compared>,
    /// Since when that is counted.
    pub back_since: Option<String>,
    /// Accounts there are, without guests.
    pub accounts: u64,
    /// Those of them not here for more than 14 days, those of
    /// [`Self::away_30`] among them.
    pub away_14: u64,
    /// Those not here for more than 30 days.
    pub away_30: u64,
    /// Those nothing says it of: not here since it is noted.
    pub away_unknown: u64,
}
