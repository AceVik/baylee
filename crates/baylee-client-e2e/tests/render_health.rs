//! A repeatable walk through the shipping locales and the lobby render budget.
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::time::Duration;

#[path = "render_health/comparison.rs"]
mod comparison;

#[test]
#[ignore = "opens a client window for the offline UI audit"]
fn all_locales_fit_the_landscape_front_door() {
    // Hold the background film at its poster frame. Its clouds and particles
    // otherwise account for more changed pixels than a missing control.
    let launch = Launch::new()
        .viewport(Viewport::PHONE)
        .preference("reduce_motion", true.into());
    e2e::run_with(launch, |client| {
        let mut problems = Vec::new();
        for language in [
            "De", "Fr", "Es", "It", "PtBr", "Ru", "Ja", "Ko", "ZhHans", "ZhHant", "En",
        ] {
            client.click(press("Front(FrontMenu)"))?;
            client.click(press(format!("Shared(PickLang({language}))")))?;
            let front = client.settled()?;
            if let Err(error) = front.expect_layout_ok() {
                problems.push(format!("{language} {error}"));
            }
            let path = client.screenshot(language)?;
            if let Err(error) = comparison::compare(&path) {
                problems.push(format!("{language} {error}"));
            }
        }
        anyhow::ensure!(problems.is_empty(), "{}", problems.join("\n"));
        Ok(())
    });
}

#[test]
#[ignore = "opens a client window and samples an offline lobby"]
fn lobby_settles_without_growing_its_tree() {
    e2e::run_with(Launch::new().viewport(Viewport::LAPTOP), |client| {
        client.play_offline()?;
        let measure = || client.devctl().post("perf", &json!({"reset":true}));
        let mut peak = 0;
        let mut floor = u64::MAX;
        std::thread::sleep(Duration::from_secs(3));
        measure()?;
        let windows = std::env::var("BAYLEE_E2E_SOAK_WINDOWS")
            .ok()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(4)
            .clamp(4, 1800);
        for _ in 0..windows {
            std::thread::sleep(Duration::from_secs(2));
            let sample = measure()?;
            let count = sample["entities"].as_u64().unwrap_or_default();
            floor = floor.min(count);
            peak = peak.max(count);
            eprintln!("lobby {sample}");
            anyhow::ensure!(count > 0 && sample["frames"].as_u64().unwrap_or(0) > 1);
        }
        anyhow::ensure!(peak - floor < 32, "idle entity range {floor}..{peak}");
        Ok(())
    });
}
