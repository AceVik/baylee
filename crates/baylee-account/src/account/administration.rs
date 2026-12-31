//! What an administrator asks Baylee Central for from the game client: a token
//! for one order at a gateway, and, for Central's own administrators, Central's
//! answers and changes (Central's `central:docs/administration.md` §"From the
//! game client (25 December 2026)"; the page's side is
//! `baylee_client_core::manage`).

use central_api::admin::client::{Ask, Change};
use central_api::wire::GatewayOrder;

use super::Account;
use crate::{Error, SignedToken};

impl Account {
    /// Central's word of this moment that this account may give `order` at
    /// `gateway`, good for that and nothing else, once. `None`: it wants the
    /// password first and signed nothing (`GatewayOrder::fresh`).
    ///
    /// # Errors
    /// `Rejected` for an account that does not administer it, and by a Central
    /// from before this order; `Conflict` for a ranked match the account plays in;
    /// failed network calls.
    pub fn order_token(
        &self,
        gateway: &str,
        order: GatewayOrder,
    ) -> Result<Option<SignedToken>, Error> {
        self.session
            .gateway_order_token(&self.http, gateway.into(), order)
            .map(|signed| signed.map(|(token, _)| token))
    }

    /// What Central answers one of its administrators.
    ///
    /// # Errors
    /// `Rejected` for an account that is none, for a value out of bounds, and by
    /// a Central from before this: there is nothing to show then, and the
    /// session is as good as before. `Busy` past its budget; failed network
    /// calls.
    pub fn administration(&self, ask: Ask) -> Result<serde_json::Value, Error> {
        self.session.administration(&self.http, ask)
    }

    /// Changes something at Central as one of its administrators. `false`: it
    /// wants the password first and did nothing.
    ///
    /// # Errors
    /// As [`Account::administration`]; `Conflict` where somebody was faster.
    pub fn change_at_central(&self, change: Change) -> Result<bool, Error> {
        self.session.administer(&self.http, change)
    }
}
