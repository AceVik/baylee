//! A level-one traveller walks the long road to Starhaven and the short road
//! home. No quest, fight or developer shortcut should be necessary.
#[path = "highlands.rs"]
mod highlands;

use super::{enter, guest, return_to_hub, ui};
use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use std::time::Duration;
use ui::{click, photograph, visible, walk};

pub(super) fn run(client: &mut Client, via_highlands: bool) -> Result<()> {
    guest(client, "Tarin")?;
    ui::name_hero(client, "Tarin")?;
    let start = enter(client)?;
    to_crest(client).context("Amberfields, Reedfen and Embercrest")?;
    if via_highlands {
        highlands::cross(client).context("the high road to Starhaven")?;
    } else {
        starhaven(client).context("High Town and the docks")?;
        travel(client, "Oberstadt", "Capital", (0, 210), None)?;
    }

    travel(client, "Goldauen", "Meadow", (210, 10), None)?;
    walk(client, 94, 10)?;
    photograph(client, "obsthaine")?;
    travel(client, "Sonnenhain", "Town", (210, 10), None)?;
    let home = client.screen()?;
    for field in [
        "level",
        "xp",
        "life",
        "gold",
        "active",
        "completed",
        "inventory",
        "decks",
    ] {
        ensure!(
            home.at("/adventure/player")[field] == start.at("/adventure/player")[field],
            "walking the trade roads changed {field}"
        );
    }
    photograph(client, "osttor")?;
    return_to_hub(client)
}

fn to_crest(client: &mut Client) -> Result<()> {
    travel(client, "Goldauen", "Meadow", (-210, 10), Some("weltkarte"))?;
    walk(client, -94, 10)?;
    photograph(client, "windmuehle")?;
    walk(client, -8, 10)?;
    walk(client, 0, -95)?;
    // Nameplates can cover the north path on small screens.
    // The atlas lets us continue on foot irrespective of patrol positions.
    travel(client, "Schilfbruch", "Fen", (0, 210), None)?;
    walk(client, 0, 128)?;
    photograph(client, "schilfbruch")?;
    walk(client, 0, 0)?;
    walk(client, 87, 0)?;
    photograph(client, "schilfweg")?;
    travel(client, "Glutkamm", "Ridge", (-210, 0), Some("passkarte"))?;
    // Keep north of the patrolling Spark keeper's clickable nameplate.
    walk(client, -126, -8)?;
    photograph(client, "glutkamm")?;
    walk(client, 0, 0)
}

fn starhaven(client: &mut Client) -> Result<()> {
    walk(client, 45, 0)?;
    photograph(client, "bergwerk")?;
    ui::hover_enemy(client, 171, "Schachtwache Runa")?;
    client.wait_until("level ten shaft guard and defeat risk", |s| {
        ui::legible(s, "Stufe 10")
            && ui::legible(s, "Bei Niederlage")
            && ui::legible(s, "Die Straße bleibt für alle offen")
    })?;
    ui::capture(client, "schachtwache")?;
    client.hover(at(4., 4.))?;
    walk(client, 0, 0)?;
    travel(client, "Oberstadt", "Capital", (0, -210), None)?;
    // Keep the final approach to the armillary clear of the chat corner
    // even at 720p. Tillo's nameplate can cover the centre of the square.
    for (x, z) in [(0, -135), (0, -68), (40, -34), (26, 27), (0, 38)] {
        walk(client, x, z)?;
    }
    photograph(client, "sternhafen")?;
    ui::talk(client, 204, "Warff")?;
    client.wait_until("armourer's wares", |s| {
        visible(s, "offers", 0) && ui::legible(s, "Bernsteinmantel")
    })?;
    photograph(client, "plattner")?;
    click(client, "close", 0)?;
    travel(
        client,
        "Hafenviertel",
        "Harbor",
        (0, -210),
        Some("stadtplan"),
    )?;
    // Take the west side of the entrance past Olek's patrol, then the
    // centre pier and its eastern edge opposite the moored ships.
    for (x, z) in [(-12, -138), (0, -64), (0, 10), (0, 72), (5, 113)] {
        walk(client, x, z)?;
    }
    photograph(client, "hafenkai")?;
    // Double back along the pier before turning east, clear of the minimap.
    walk(client, 0, 29)?;
    walk(client, 68, 16)?;
    walk(client, 129, 20)?;
    photograph(client, "leuchtturm")?;
    client.press("H")?;
    client.wait_until("auction house available at the docks", |s| {
        ui::legible(s, "0 / 5") && visible(s, "market-tab", 1)
    })?;
    photograph(client, "hafenhandel")?;
    click(client, "close", 0)
}

/// The order of exits in the package can differ from their order on the
/// map. Accept exactly one visible travel button bearing the destination.
fn atlas_exit(screen: &Screen, caption: &str) -> Option<u8> {
    let rows = screen.at("/ui_nodes").as_array()?;
    let start = screen.nodes().len().checked_sub(rows.len())?;
    let mut exits = rows.iter().enumerate().filter_map(|(index, row)| {
        let stop = &row["stop"];
        if stop["table"] != "adventure" || stop["id"] != "atlas-trip" {
            return None;
        }
        let item = u8::try_from(stop["item"].as_u64()?).ok()?;
        let matches = ui::matches(screen, "atlas-trip", item);
        let [rect] = matches.as_slice() else {
            return None;
        };
        screen
            .subtree(start + index)
            .any(|(i, node)| {
                !node.hidden
                    && node.text.as_ref().is_some_and(|s| s.contains(caption))
                    && !node.rect.is_empty()
                    && rect.contains(&node.rect, 1.)
                    && screen.clipped_by(i).is_none()
            })
            .then_some(item)
    });
    let first = exits.next()?;
    exits.next().is_none().then_some(first)
}

fn travel(
    client: &mut Client,
    caption: &str,
    zone: &str,
    gate: (i16, i16),
    picture: Option<&str>,
) -> Result<()> {
    client.press("M")?;
    client.wait_until(&format!("route to {caption}"), |s| {
        atlas_exit(s, caption).is_some()
    })?;
    if let Some(name) = picture {
        photograph(client, name)?;
    }
    let screen = client.settled()?;
    let item = atlas_exit(&screen, caption).context("destination lost after map layout")?;
    click(client, "atlas-trip", item)?;
    arrive(client, zone, gate)
}

fn arrive(client: &Client, zone: &str, (x, z): (i16, i16)) -> Result<()> {
    let screen = client.wait_for(
        &format!("arrival in {zone}"),
        Duration::from_secs(60),
        |s| {
            s.at("/adventure/player/zone") == zone
                && !s.flag("/adventure/player/paused")
                && s.at("/adventure/ground/origin").is_array()
                && visible(s, "journal", 0)
        },
    )?;
    let landing = screen.at("/adventure/player/at");
    ensure!(
        landing["x"] == x && landing["z"] == z && screen.flag("/adventure/player/near_exit"),
        "expected the reciprocal {zone} gate ({x},{z}), got {landing}"
    );
    // The camera resets on each handoff. Frame the road ahead even on
    // the smallest viewport so the next ground click clears the HUD.
    let window = screen.window();
    client.scroll(at(window.w * 0.5, window.h * 0.5), 6.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn select_only_a_visible_destination_on_its_own_travel_button() {
        let row = |item: u8, top: i32| {
            json!({
                "x":40,"y":top,"w":200,"h":60,
                "stop":{"table":"adventure","id":"atlas-trip","item":item}
            })
        };
        let label =
            |top: i32| json!({"d":1,"x":45,"y":top,"w":150,"h":25,"t":"Sternhafen · Oberstadt"});
        let screen = |rows| {
            Screen::new(
                json!({"shell_nodes":[{"t":"Oberstadt"}],"ui_nodes":rows}),
                (800., 600.),
            )
        };
        let mut rows = vec![row(2, 20), label(30), row(0, 100)];
        assert_eq!(atlas_exit(&screen(rows.clone()), "Oberstadt"), Some(2));
        assert_eq!(atlas_exit(&screen(rows.clone()), "Hafenviertel"), None);
        rows.push(label(110));
        assert_eq!(atlas_exit(&screen(rows.clone()), "Oberstadt"), None);
        rows[1]["hid"] = true.into();
        assert_eq!(atlas_exit(&screen(rows.clone()), "Oberstadt"), Some(0));
        rows[2]["center_clipped"] = true.into();
        assert_eq!(atlas_exit(&screen(rows), "Oberstadt"), None);
    }
}
