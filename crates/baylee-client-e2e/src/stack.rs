//! A gateway of this machine, for the tests that need a real one: a local
//! guest stack named by its port (`docs/dev/e2e.md` §"Losing the connection").
use crate::{
    client::{Client, Launch},
    devctl::Devctl,
    screen::{Screen, press},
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
    /// From the front door to the tables of the stack, as a guest called `name`.
    pub fn enter_as_a_guest(&self, name: &str) -> Result<()> {
        self.press_the_guests_door()?;
        self.wait_until("the guest form", |s| {
            s.at_rest() && s.control("Shared(Focus(GuestName))").is_some()
        })?;
        self.type_text(name)?;
        self.click(press("Front(Submit)"))?;
        self.reach_the_lobby()?;
        self.open_the_tables()?;
        Ok(())
    }

    /// From there to the opening hand of a game against the house that the
    /// gateway hosts. A new guest has no deck and takes one of the house's.
    pub fn play_the_house_as_a_guest(&self) -> Result<Screen> {
        self.click(press("Play(House)"))?;
        let offered = |s: &Screen| s.control("Decks(AddAndUse(1))").is_some();
        self.wait_until("the house's decks", offered)?;
        self.settled()?;
        self.click(press("Decks(AddAndUse(1))"))?;
        self.wait_until("the chosen deck", |s| s.at_rest() && !offered(s))?;
        self.sit_down_with_the_house()
    }

    /// From the front door of a client that was started again back to the
    /// stack, as the guest it kept: its door asks for no name. Ends in the
    /// lobby, or in the game this guest still sits in.
    pub fn enter_as_the_kept_guest(&self) -> Result<()> {
        self.press_the_guests_door()?;
        self.reach_the_lobby()
    }

    fn press_the_guests_door(&self) -> Result<()> {
        // Never a row the client lists by itself: this one is the stack's.
        for step in [
            "Front(WithoutAccount)",
            "Front(StackGateway { save: false })",
            "Front(GuestFace)",
        ] {
            self.wait_until(step, |s| s.at_rest() && s.control(step).is_some())?;
            self.click(press(step))?;
        }
        Ok(())
    }

    fn reach_the_lobby(&self) -> Result<()> {
        self.wait_until("the gateway's lobby", |s| {
            s.in_duel()
                || (s.flag("/account/gateway_authenticated")
                    && !s.flag("/account/entrance_active")
                    && !s.flag("/account/journey_active"))
        })?;
        Ok(())
    }
}
