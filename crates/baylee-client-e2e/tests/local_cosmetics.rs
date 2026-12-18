//! Explicitly local, unpublished motion artwork. The ordinary E2E suite
//! needs neither files nor an encoder and opens no extra window for this.
use anyhow::Context;
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::{
    env, fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const SOURCE: &str = "BAYLEE_E2E_COSMETICS";
const LENGTH_MS: u64 = 8_500;

#[test]
#[ignore = "requires BAYLEE_E2E_COSMETICS and a passive desktop client"]
fn local_cosmetics() {
    let Some(directory) = env::var_os(SOURCE) else {
        return;
    };
    let directory = PathBuf::from(directory);
    assert!(
        directory.is_absolute() && directory.is_dir(),
        "expected an absolute fixture directory"
    );
    for name in ["Sleeve.webp", "Spielmatte.webp"] {
        assert!(
            directory
                .join(name)
                .symlink_metadata()
                .is_ok_and(|f| f.is_file()),
            "missing {name}"
        );
    }
    let stills = env::var_os("BAYLEE_E2E_POSTERS_ONLY").is_some();
    let launch = Launch::new()
        .lang("de")
        .viewport(Viewport::FULL_HD)
        .preference("reduce_motion", json!(false))
        .env(SOURCE, directory.to_str().expect("UTF-8 fixture path"));
    e2e::run_with(launch, |client| {
        stage(client, "local_appearance")?;
        client.wait_until("offline sleeve", |s| {
            s.shows("Wintersonne") && s.shows("Kartenhülle")
        })?;
        photograph(client, "sleeve")?;
        if !stills {
            record(client, "sleeve")?;
        }
        client.click(text("Spielmatte"))?;
        client.settled()?;
        photograph(client, "playmat")?;
        if !stills {
            record(client, "playmat")?;
        }
        client.press("Escape")?;
        client.wait_until("gallery closed", |s| !s.shows("Wintersonne"))?;

        // The real local host waits at the first priority decision.
        let response = client
            .devctl()
            .post("advent", &json!({"action":"launch","door":8}))?;
        ensure!(response["ok"] == true, "{response}");
        client.wait_for("offline duel", Duration::from_secs(60), |s| {
            s.at_rest() && s.at("/phase") == "Playing" && s.locate(&in_hand("Giant Growth")).is_ok()
        })?;
        stage(client, "local_table")?;
        client.settled()?;
        if !stills {
            record(client, "table")?;
        }
        photograph(client, "table")?;
        client.resize(Viewport::QHD)?;
        photograph(client, "wide")?;
        client.resize(Viewport {
            name: "portrait-table",
            width: 720,
            height: 960,
        })?;
        photograph(client, "portrait")?;
        if env::var_os("BAYLEE_E2E_UHD").is_some() {
            client.resize(Viewport::UHD)?;
            photograph(client, "uhd")?;
        }
        Ok(())
    });
}

fn stage(client: &Client, action: &str) -> Result<()> {
    let reply = client.devctl().post("advent", &json!({"action":action}))?;
    ensure!(reply["ok"] == true, "{reply}");
    Ok(())
}

fn photograph(client: &mut Client, name: &str) -> Result<()> {
    client.hover(at(95.0, 120.0))?;
    client.settled()?;
    let path = client.screenshot(name)?;
    // A passive Metal window can still be occluded during the first
    // capture after a resize. Never accept an empty drawable as evidence.
    for attempt in 0..3 {
        if attempt != 0 {
            client.devctl().post("screenshot", &json!({"path": path}))?;
        }
        let frame = image::open(&path)?.into_rgb8();
        if frame.as_raw().iter().any(|&value| value > 0) {
            return Ok(());
        }
    }
    anyhow::bail!("no visible pixels in {name} after three captures")
}

/// Record each surface separately and keep the camera fixed. Check
/// the actual texture to rule out a still poster
/// under moving particles, a spinning finish or the live 3D background.
fn record(client: &Client, name: &str) -> Result<()> {
    let start = client.devctl().post(
        "recording/start",
        &json!({"duration_ms": LENGTH_MS, "fps": 24, "video": true}),
    )?;
    let id = start["recording"]["id"]
        .as_str()
        .context("missing recording id")?;
    ensure!(id.len() == 36 && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-'));
    let directory = env::temp_dir().join(format!("baylee-recording-{id}"));
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut probes = [
        std::collections::BTreeSet::new(),
        std::collections::BTreeSet::new(),
    ];
    loop {
        ensure!(Instant::now() < deadline, "{name} recording timed out");
        std::thread::sleep(Duration::from_millis(150));
        let response = client
            .devctl()
            .get("recording/status", Duration::from_secs(8))?;
        let status = &response["recording"];
        ensure!(status["id"] == id && status["error"].is_null(), "{status}");
        match status["phase"].as_str() {
            Some("starting" | "draining") => {}
            Some("capturing") => {
                let sample = client
                    .devctl()
                    .post("advent", &json!({"action":"local_frames"}))?;
                for (i, probe) in probes.iter_mut().enumerate() {
                    probe.insert(
                        sample["frames"][i]
                            .as_u64()
                            .context("missing texture probe")?,
                    );
                }
            }
            Some("complete") => {
                ensure!(
                    status["reason"] == "duration"
                        && status["written"].as_u64().is_some_and(|n| n >= 8),
                    "{status}"
                );
                save_clip(&directory, &client.dir().join(format!("{name}.mp4")))?;
                break;
            }
            _ => bail!("unexpected recording status: {status}"),
        }
    }
    for (texture, probe) in ["sleeve", "playmat"].into_iter().zip(probes) {
        if name != "table" && name != texture {
            continue;
        }
        println!(
            "{name}: {texture} showed {} distinct sampled frames",
            probe.len()
        );
        ensure!(
            probe.len() >= 6,
            "{name}: {texture} motion missing ({} distinct frames)",
            probe.len()
        );
    }
    Ok(())
}

fn save_clip(directory: &Path, destination: &Path) -> Result<()> {
    let recording = directory.join("recording.mp4");
    ensure!(directory.symlink_metadata()?.is_dir() && recording.symlink_metadata()?.is_file());
    ensure!(fs::copy(recording, destination)? > 32, "empty recording");
    Ok(())
}
