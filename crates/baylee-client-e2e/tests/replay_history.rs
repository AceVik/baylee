//! Exercise recorded games without relying on a user's library or identity.
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::time::Duration;

#[test]
#[ignore = "opens a client window for the bundled bot replay"]
fn seek_and_open_history() {
    let record = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../baylee-gamehost/tests/miracle_records/house-s7.jsonl"
    );
    e2e::run_with(
        Launch::new()
            .lang("de")
            .viewport(Viewport::LAPTOP)
            .env("BAYLEE_REPLAY", record),
        |client| {
            let loaded = client.wait_for("replay", Duration::from_secs(60), |s| {
                s.at("/replay/steps").as_u64().unwrap_or_default() > 0
                    && s.at("/replay/loading").is_null()
            })?;
            let steps = loaded.at("/replay/steps").as_u64().unwrap_or_default();
            let step = (steps * 3 / 4).min(245);
            client
                .devctl()
                .post("replay", &json!({"command":"pause"}))?;
            client
                .devctl()
                .post("replay", &json!({"command":"seek","step":step}))?;
            client.wait_until("paused at the requested step", |s| {
                !s.flag("/replay/playing") && s.at("/replay/step").as_u64() == Some(step)
            })?;
            client.screenshot("timeline")?;
            client.press("L")?;
            client.settled()?;
            client.screenshot("history")?;
            client.resize(Viewport::PHONE)?;
            client.screenshot("phone")?;
            Ok(())
        },
    );
}
