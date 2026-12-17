//! The northern loop from Embercrest to Starhaven's eastern gate.
use super::{travel, ui};
use baylee_client_e2e::prelude::*;
use ui::{photograph, walk};

pub(super) fn cross(client: &mut Client) -> Result<()> {
    // Reach each crossroads before turning. A diagonal shortcut through
    // the camps would put a level-one traveller in pursuit range.
    travel(
        client,
        "Frosthain",
        "Frost",
        (0, 450),
        Some("hochlandkarte"),
    )?;
    walk(client, -13, 387)?;
    photograph(client, "frosthain")?;
    for z in [270, 170, 60, 0] {
        walk(client, 0, z)?;
    }
    travel(client, "Sonnenklamm", "Gorge", (-450, 0), None)?;
    walk(client, -337, -8)?;
    photograph(client, "sonnenklamm")?;
    // Sora patrols the south edge of this road. Aim above the entire
    // sweep of her nameplate where the path narrows by the well.
    for (x, z) in [(-225, 0), (-110, -27), (0, 0)] {
        walk(client, x, z)?;
    }
    travel(
        client,
        "Mondblütenhain",
        "Bloom",
        (0, -450),
        Some("klammkarte"),
    )?;
    south_road(client)?;
    photograph(client, "mondbluetenhain")?;

    travel(client, "Sturmkrone", "Summit", (0, -450), None)?;
    south_road(client)?;
    for z in [-50, 0, 56, 112] {
        walk(client, 0, z)?;
    }
    walk(client, 68, 112)?;
    photograph(client, "sturmkrone")?;
    ui::hover_enemy(client, 413, "Sturmherrin Vael")?;
    client.wait_until("level thirty storm keeper and defeat risk", |s| {
        ui::legible(s, "Stufe 30") && ui::legible(s, "Bei Niederlage")
    })?;
    ui::capture(client, "sturmherrin")?;
    client.hover(at(4., 4.))?;
    walk(client, 0, 112)?;
    walk(client, 0, 0)?;
    travel(
        client,
        "Oberstadt",
        "Capital",
        (210, 0),
        Some("gipfelkarte"),
    )?;
    photograph(client, "sternhafen-osttor")
}

// Southward clicks have to clear both the chat corner and the action bar.
// The two northern entrances share a straight avenue of the same length.
fn south_road(client: &Client) -> Result<()> {
    for (x, z) in [(-10, -381), (-10, -312), (0, -243), (0, -174), (0, -105)] {
        walk(client, x, z)?;
    }
    Ok(())
}
