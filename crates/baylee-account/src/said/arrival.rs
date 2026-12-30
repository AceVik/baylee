use crate::ranked::Id;

/// What a signed-in account brings to the game.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrival {
    /// Its stable public id at Central.
    pub public_id: Id,
    /// Its `Name#tag`, or its username; none if Central did not say.
    pub handle: Option<String>,
    /// Its preferences as it keeps them (`Preferences::from_account`).
    pub preferences: serde_json::Value,
    /// Its gateways as it keeps them.
    pub gateways: Vec<String>,
    /// Central's own terms in force are not accepted yet.
    pub terms_open: bool,
}

crate::clerk::wire::record!(Arrival {
    public_id: Id,
    handle: Option<String>,
    preferences: serde_json::Value,
    gateways: Vec<String>,
    terms_open: bool,
});
