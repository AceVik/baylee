//! A gateway of this machine, for the tests that need a real one: a local
//! guest stack named by its port (`docs/dev/e2e.md` §"Losing the connection").
use crate::{
    client::{Client, Launch},
    devctl::Devctl,
    screen::press,
};
use anyhow::Result;
use serde_json::json;
use std::time::Duration;

/// The local stack's port, once it has said that it takes guests and asks for
/// no terms: never a gateway somebody plays on.
///
/// # Panics
///
/// When the port names a gateway that is not such a stack.
#[must_use]
pub fn port() -> Option<u16> {
    let Ok(port) = std::env::var("BAYLEE_E2E_STACK_PORT") else {
        eprintln!("skipped: BAYLEE_E2E_STACK_PORT names no local stack");
        return None;
    };
    let port = port.parse().expect("a port");
    let info = Devctl::new(port)
        .get("info", Duration::from_secs(5))
        .expect("the local stack answers");
    assert!(
        info["guests"] == true && info["auth_mode"] == "guests" && info["terms"].is_null(),
        "expected a private guest-only loopback stack without terms: {info}"
    );
    Some(port)
}

/// A client whose only gateway is `origin`.
#[must_use]
pub fn launch(origin: &str) -> Launch {
    Launch::new()
        .setting("gateways", json!([origin]))
        .env("BAYLEE_GATEWAY", origin)
        .env("BAYLEE_DEV_WORLD_GATEWAY", origin)
        .env("BAYLEE_CENTRAL_DEV_ENDPOINT", "http://127.0.0.1:9")
        .env("BAYLEE_GAME", "")
        .env("BAYLEE_SEAT_TOKEN", "")
        .env("BAYLEE_REPLAY", "")
}

impl Client {
    /// From the front door to the stack's lobby, as a guest called `name`.
    pub fn enter_as_a_guest(&self, name: &str) -> Result<()> {
        // Never a row the client lists by itself: this one is the stack's.
        for step in [
            "Front(WithoutAccount)",
            "Front(StackGateway { save: false })",
            "Front(GuestFace)",
        ] {
            self.wait_until(step, |s| s.at_rest() && s.control(step).is_some())?;
            self.click(press(step))?;
        }
        self.wait_until("the guest form", |s| {
            s.at_rest() && s.control("Shared(Focus(GuestName))").is_some()
        })?;
        self.type_text(name)?;
        self.click(press("Front(Submit)"))?;
        self.wait_until("the gateway's lobby", |s| {
            s.flag("/account/gateway_authenticated")
                && !s.flag("/account/entrance_active")
                && !s.flag("/account/journey_active")
                && s.control("Play(CreateTable)").is_some()
        })?;
        Ok(())
    }
}
