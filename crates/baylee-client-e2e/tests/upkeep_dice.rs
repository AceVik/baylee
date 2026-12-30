//! The dice preview cycles through every face while the local engine waits on
//! one decision. No throw may answer it or move the game forward.

use baylee_client_e2e::prelude::*;
use std::time::{Duration, Instant};

const ROLL: &str = "Würfeln";
const MOVING: &str = "Würfelt…";

fn throw(client: &Client) -> Result<()> {
    client.click(text(ROLL))?;
    client.wait_until("the dice in motion", |s| s.shows(MOVING))?;
    client.hover(at(95., 120.))
}

fn landed(client: &Client, faces: [&str; 2]) -> Result<()> {
    let result = client.wait_for(
        "both dice faces and the reroll button",
        Duration::from_secs(40),
        |s| !s.shows(MOVING) && s.shows(ROLL) && faces.iter().all(|face| s.shows(face)),
    )?;
    for face in faces {
        let rect = result.locate(&text(face))?;
        ensure!(
            !rect.is_empty() && result.window().contains(&rect, 1.),
            "result {face} is not visible at {rect}"
        );
    }
    Ok(())
}

fn record(client: &Client, name: &str, faces: [&str; 2], slow: bool) -> Result<()> {
    // At full HD a readback may take several frames. Slow the virtual clock
    // for a master whose frames can be played at their original virtual times.
    let (speed, duration, lead) = if slow {
        (0.125, 22_000, 2100)
    } else {
        (1., 3500, 270)
    };
    client.timescale(speed)?;
    let id = client.start_clip(duration)?;
    eprintln!("{name} frames in baylee-recording-{id}");
    std::thread::sleep(Duration::from_millis(lead));
    throw(client)?;
    landed(client, faces)?;
    client.finish_clip(&id, name, || Ok(()))?;
    client.timescale(1.)
}

// Text survives even a broken material pipeline. Compare the first result
// with the cleared felt in the same fixed Full HD shot. The left lane has
// a broad ivory surface, the right lane just the pale lightning inlay.
fn check_dice(landed: &std::path::Path, cleared: &std::path::Path) -> Result<()> {
    let dice = image::open(landed)?.into_luma8();
    let felt = image::open(cleared)?.into_luma8();
    ensure!(dice.dimensions() == (1920, 1080) && felt.dimensions() == dice.dimensions());
    for (name, left, minimum) in [("ivory", 755, 1200), ("onyx", 1010, 75)] {
        let mut bright = 0;
        for y in 340..620 {
            for x in left..left + 155 {
                if dice.get_pixel(x, y)[0].saturating_sub(felt.get_pixel(x, y)[0]) > 100 {
                    bright += 1;
                }
            }
        }
        ensure!(
            bright >= minimum,
            "missing {name} die in {} ({bright} bright pixels)",
            landed.display()
        );
    }
    Ok(())
}

#[test]
#[ignore = "opens a passive client window: cargo dev e2e upkeep_dice"]
fn upkeep_dice_roll_at_the_house_table() {
    let mut launch = Launch::new()
        .lang("de")
        .viewport(Viewport::FULL_HD)
        .preference("reduce_motion", false.into())
        // The clock would light the felt by the hour, and two runs are compared.
        .preference("sky", "day".into())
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
        let video = std::env::var("BAYLEE_E2E_VIDEO").unwrap_or_default();
        let mut first = None;
        for (index, (shot, faces)) in [
            ("dice-landed", ["Hellsicht 3", "Blitz"]),
            ("dice-rerolled", ["Grab", "Leben +1"]),
            ("eye-prison", ["Auge", "Gefängnis"]),
            ("warrior-beast", ["Krieger", "Bestie"]),
            ("lightning-scry", ["Blitz", "Hellsicht 3"]),
            ("life-grave", ["Leben +1", "Grab"]),
            ("prison-eye", ["Gefängnis", "Auge"]),
            ("beast-warrior", ["Bestie", "Krieger"]),
        ]
        .into_iter()
        .enumerate()
        {
            if index < 4 && matches!(video.as_str(), "1" | "dice-study") {
                record(client, shot, faces, video == "dice-study")?;
            } else {
                let start = Instant::now();
                throw(client)?;
                if index == 0 {
                    std::thread::sleep(Duration::from_millis(650).saturating_sub(start.elapsed()));
                    client.screenshot("dice-in-flight")?;
                }
                landed(client, faces)?;
            }
            let path = client.screenshot(shot)?;
            first.get_or_insert(path);
        }
        let cleared = client.wait_until("the result clears on its own", |s| {
            s.shows(ROLL) && !s.shows(MOVING) && !s.shows("Bestie") && !s.shows("Krieger")
        })?;
        ensure!(
            cleared.at("/view/seq") == ready.at("/view/seq")
                && cleared.at("/interaction/pending") == ready.at("/interaction/pending")
                && cleared.control("Confirm").is_some(),
            "the preview changed the game or consumed priority"
        );
        check_dice(&first.expect("eight shots"), &client.screenshot("cleared")?)
    });
}
