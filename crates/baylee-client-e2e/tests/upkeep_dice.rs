//! The dice preview cycles through every face while the local engine waits on
//! one decision. No throw may answer it or move the game forward.

use baylee_client_e2e::prelude::*;
use std::time::{Duration, Instant};

const ROLL: &str = "Roll dice";
const MOVING: &str = "Rolling…";

fn throw(client: &Client) -> Result<()> {
    client.click(text(ROLL))?;
    client.wait_until("the dice in motion", |s| s.shows(MOVING))?;
    client.hover(at(95., 120.))
}

fn landed(client: &Client, faces: [&str; 2]) -> Result<()> {
    let result = client.wait_until("both dice faces and the reroll button", |s| {
        !s.shows(MOVING) && s.shows(ROLL) && faces.iter().all(|face| s.shows(face))
    })?;
    for face in faces {
        let rect = result.locate(&text(face))?;
        ensure!(
            !rect.is_empty() && result.window().contains(&rect, 1.),
            "result {face} is not visible at {rect}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "opens a passive client window: cargo dev e2e upkeep_dice"]
fn upkeep_dice_roll_at_the_house_table() {
    let mut launch = Launch::new()
        .viewport(Viewport::FULL_HD)
        .preference("reduce_motion", false.into())
        .env("BAYLEE_PREVIEW_DICE", "1")
        .env("BAYLEE_DEV_SEED", "4242")
        .env(
            "BAYLEE_DEV_SEAT_BOARD",
            "Forest;Forest;Grizzly Bears;Craw Wurm;1:Plains;1:Wall of Swords",
        );
    // Keep the normal suite silent. A listener can opt into just the game effects.
    if std::env::var("BAYLEE_E2E_DICE_SOUND").is_ok_and(|v| v == "1") {
        launch = launch
            .setting("music", serde_json::json!({"muted": true}))
            .env("BAYLEE_DEV_SOUND", "1");
    }
    e2e::run_with(launch, |client| {
        client.play_local_table(2)?;
        let ready = client.wait_until("the preview at a priority stop", |s| {
            !s.at("/interaction/pending/Priority").is_null()
                && s.control("Confirm").is_some()
                && s.shows(ROLL)
        })?;
        let start = Instant::now();
        throw(client)?;
        std::thread::sleep(Duration::from_millis(650).saturating_sub(start.elapsed()));
        client.screenshot("dice-in-flight")?;
        landed(client, ["Scry 3", "Lightning"])?;
        client.screenshot("dice-landed")?;

        // The second throw starts from the first result. Don't interrupt the
        // native recorder with another GPU screenshot request during the toss.
        let clip = std::env::var_os("BAYLEE_E2E_VIDEO")
            .map(|_| client.start_clip(3500))
            .transpose()?;
        if let Some(id) = &clip {
            eprintln!("Full-resolution roll frames in baylee-recording-{id}");
            std::thread::sleep(Duration::from_millis(270));
        }
        throw(client)?;
        landed(client, ["Grave", "Life +1"])?;
        if let Some(id) = clip {
            client.finish_clip(&id, "dice-reroll", || Ok(()))?;
        }
        client.screenshot("dice-rerolled")?;
        for (shot, faces) in [
            ("eye-prison", ["Eye", "Prison"]),
            ("warrior-beast", ["Warrior", "Beast"]),
            ("lightning-scry", ["Lightning", "Scry 3"]),
            ("life-grave", ["Life +1", "Grave"]),
            ("prison-eye", ["Prison", "Eye"]),
            ("beast-warrior", ["Beast", "Warrior"]),
        ] {
            throw(client)?;
            landed(client, faces)?;
            client.screenshot(shot)?;
        }
        let cleared = client.wait_until("the result clears on its own", |s| {
            s.shows(ROLL) && !s.shows(MOVING) && !s.shows("Beast") && !s.shows("Warrior")
        })?;
        ensure!(
            cleared.at("/view/seq") == ready.at("/view/seq")
                && cleared.at("/interaction/pending") == ready.at("/interaction/pending")
                && cleared.control("Confirm").is_some(),
            "the preview changed the game or consumed priority"
        );
        Ok(())
    });
}
