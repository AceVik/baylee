//! How the running games stand: `GET /manage/tables`. What a table is, and who
//! sits there, is in `GET /manage/live`.

use serde::Deserialize;

/// `GET /manage/tables`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Tables {
    /// The gateway's clock when it answered.
    pub at: String,
    /// The tables, as `GET /manage/live` lists them.
    pub tables: Vec<TableNow>,
}

/// How a table stands.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct TableNow {
    /// The game's id.
    pub id: String,
    /// The turn it is in; none where its engine does not say.
    pub turn: Option<u32>,
    /// Each seat's life, in seat order; none where its engine does not say.
    pub life: Option<Vec<i32>>,
    /// Whose decision the game waits for.
    pub asked: Vec<Asked>,
    /// Who is away and may still come back.
    pub away: Vec<Away>,
    /// Whether a line can be said to it. Not to a ranked table, whose players
    /// this gateway does not know by their accounts.
    pub say: bool,
    /// Whether a person can be taken out of it: a waiting room of the lobby.
    pub remove: bool,
}

/// A seat the game waits for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Asked {
    /// Which.
    pub seat: u8,
    /// Since when it waits.
    pub since: String,
}

/// A seat whose player is away and may still come back.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Away {
    /// Which.
    pub seat: u8,
    /// Since when.
    pub since: String,
    /// When the house plays on for them, which may have passed; none where the
    /// gateway does not know. They may still come back after it.
    pub until: Option<String>,
}
