//! Adventure actions by visible hit area, followed by server confirmation.

use anyhow::Context as _;
use baylee_client_e2e::prelude::*;
use serde_json::Value;
use std::time::Duration;

pub(super) fn matches(screen: &Screen, id: &str, item: u8) -> Vec<Rect> {
    screen
        .at("/ui_nodes")
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|row| {
            let stop = &row["stop"];
            if stop["table"] != "adventure"
                || stop["id"] != id
                || stop["item"] != item
                || row["hid"] == true
                || row["center_clipped"] == true
                || row["no_camera"] == true
            {
                return None;
            }
            let [x, y, w, h] =
                ["x", "y", "w", "h"].map(|key| serde_json::from_value(row[key].clone()).ok());
            let rect = Rect::new(x?, y?, w?, h?);
            (!rect.is_empty() && screen.window().contains(&rect, 1.0)).then_some(rect)
        })
        .collect()
}

pub(super) fn visible(screen: &Screen, id: &str, item: u8) -> bool {
    matches(screen, id, item).len() == 1
}

/// A feed can contain the message but lay it out above the scroll viewport.
/// Check the actual text rectangle after layout, including ancestor clips.
pub(super) fn legible(screen: &Screen, words: &str) -> bool {
    screen.nodes().iter().enumerate().any(|(index, node)| {
        !node.hidden
            && node.text.as_ref().is_some_and(|t| t.contains(words))
            && !node.rect.is_empty()
            && screen.window().contains(&node.rect, 1.)
            && screen.clipped_by(index).is_none()
    })
}

pub(super) fn click(client: &Client, id: &str, item: u8) -> Result<()> {
    let target = format!("one visible Adventure button {id}[{item}]");
    let screen = client.wait_until(&target, |s| visible(s, id, item))?;
    let (x, y) = matches(&screen, id, item)[0].centre();
    client
        .click(at(x, y))
        .with_context(|| format!("click {target}"))
}

pub(super) fn name_hero(client: &Client, name: &str) -> Result<()> {
    click(client, "hero-name", 0)?;
    client.type_text(name)?;
    client.press("Enter")?;
    client.wait_until("character name visible", |s| legible(s, name))?;
    Ok(())
}

pub(super) fn turn_preview(client: &Client) -> Result<()> {
    let before = client.screen()?;
    let angle = before
        .at("/adventure/yaw")
        .as_f64()
        .context("missing preview angle")?;
    let window = before.window();
    let x = window.w * 0.50;
    let y = window.h * 0.46;
    client.drag(at(x, y), at(x + 54., y))?;
    client.wait_until("drag changed only preview facing", |s| {
        s.at("/adventure/draft") == before.at("/adventure/draft")
            && s.at("/adventure/yaw")
                .as_f64()
                .is_some_and(|yaw| (yaw - angle).abs() > 0.01)
    })?;
    Ok(())
}

fn point(value: &Value) -> Result<[f32; 2]> {
    serde_json::from_value(value.clone()).context("no screen projection from the Adventure camera")
}

/// Drag the visible track itself, including pointer capture on the thumb.
pub(super) fn slide(client: &Client, id: &str, position: f32) -> Result<()> {
    let screen = client.wait_until(id, |s| visible(s, id, 0))?;
    let track = matches(&screen, id, 0)[0];
    let (x, y) = track.centre();
    client
        .drag(at(x, y), at(track.x + position * track.w, y))
        .with_context(|| format!("drag {id}"))
}

/// Reconstruct the camera's affine ground map for this frame. Protocol
/// coordinates are decimetres and the two basis vectors are one metre.
fn floor(map: &Value, x: i16, z: i16) -> Result<[f32; 2]> {
    let origin = point(&map["origin"])?;
    let east = point(&map["east"])?;
    let south = point(&map["south"])?;
    Ok([0, 1].map(|i| {
        origin[i]
            + (east[i] - origin[i]) * f32::from(x) / 10.0
            + (south[i] - origin[i]) * f32::from(z) / 10.0
    }))
}

/// The camera follows the rendered player, who trails the last reported
/// server position. Wait for the view to stop moving before aiming again.
fn still(client: &Client) -> Result<Screen> {
    let map = "/adventure/ground/origin";
    let mut previous = client.screen()?;
    for _ in 0..50 {
        std::thread::sleep(Duration::from_millis(150));
        let now = client.screen()?;
        if !now.at(map).is_null()
            && now.at(map) == previous.at(map)
            && !now.flag("/adventure/player/paused")
        {
            return Ok(now);
        }
        previous = now;
    }
    bail!("the Adventure camera never came to rest")
}

fn aim(client: &Client, screen: &Screen, [x, y]: [f32; 2]) -> Result<()> {
    ensure!(
        screen.window().holds(x, y),
        "target at ({x:.1}, {y:.1}) is outside the viewport"
    );
    client.click(at(x, y))
}

pub(super) fn town_waypoint(client: &mut Client) -> Result<()> {
    let screen = still(client)?;
    photograph(client, "portal")?;
    aim(
        client,
        &screen,
        point(screen.at("/adventure/ground/waypoint"))?,
    )?;
    client.wait_until("portal opens destinations", |s| visible(s, "atlas-trip", 0))?;
    photograph(client, "portalziele")?;
    click(client, "atlas-trip", 0)
}

/// Start a walk on visible ground. At a region edge the realm transfers
/// the hero before the destination is reached, so wait for the other map.
pub(super) fn start_walk(client: &Client, x: i16, z: i16) -> Result<()> {
    let screen = still(client)?;
    aim(
        client,
        &screen,
        floor(screen.at("/adventure/ground"), x, z)?,
    )
}

pub(super) fn walk(client: &Client, x: i16, z: i16) -> Result<()> {
    start_walk(client, x, z)?;
    client.wait_until(&format!("arrival at ({x}, {z})"), |s| {
        let at = s.at("/adventure/player/at");
        at["x"].as_i64().is_some_and(|v| v.abs_diff(x.into()) <= 2)
            && at["z"].as_i64().is_some_and(|v| v.abs_diff(z.into()) <= 2)
    })?;
    Ok(())
}

fn resident(screen: &Screen, speaker: u16, name: &str) -> Result<[f32; 2]> {
    let npc = screen
        .at("/adventure/npcs")
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| row["id"] == speaker)
        .with_context(|| format!("{name} absent from this area"))?;
    point(&npc["screen"])
}

pub(super) fn hover_enemy(client: &Client, id: u16, name: &str) -> Result<()> {
    let screen = still(client)?;
    let [x, y] = resident(&screen, id, name)?;
    ensure!(screen.window().holds(x, y), "{name} outside the viewport");
    client.hover(at(x, y))?;
    client.wait_until("neutral enemy card without dialogue", |s| {
        s.at("/adventure/dialogue").is_null() && s.shows("Neutral") && s.shows(name)
    })?;
    Ok(())
}

pub(super) fn inspect_enemy(
    client: &mut Client,
    id: u16,
    name: &str,
    photo: &str,
    challenge: bool,
) -> Result<()> {
    hover_enemy(client, id, name)?;
    capture(client, photo)?;
    if challenge {
        // A patrol keeps moving while inspected. Pick its new location.
        let screen = client.screen()?;
        aim(client, &screen, resident(&screen, id, name)?)?;
    } else {
        client.hover(at(4., 4.))?;
    }
    Ok(())
}

pub(super) fn talk(client: &Client, speaker: u16, name: &str) -> Result<()> {
    let screen = still(client)?;
    aim(client, &screen, resident(&screen, speaker, name)?)?;
    client
        .wait_until(&format!("{name}'s conversation"), |s| {
            s.at("/adventure/dialogue") == speaker && visible(s, "close", 0)
        })?
        .expect_shows(name)
}

pub(super) fn photograph(client: &mut Client, name: &str) -> Result<()> {
    // Let hover highlights fade and give freshly mounted meshes time to draw.
    client.hover(at(4., 4.))?;
    client.settled()?;
    std::thread::sleep(Duration::from_millis(500));
    capture(client, name)
}

pub(super) fn capture(client: &mut Client, name: &str) -> Result<()> {
    let path = client.screenshot(name)?;
    let image = image::open(&path)?.into_luma8();
    let viewport = client.viewport();
    ensure!(
        image.dimensions() == (viewport.width, viewport.height),
        "{name}: wrong capture size"
    );
    let mut levels = [0_usize; 256];
    for &luma in image.as_raw() {
        levels[usize::from(luma)] += 1;
    }
    // Require contrast across the picture. One stray bright pixel in an
    // otherwise black drawable must not turn a failed capture into a pass.
    let percentile = |percent: usize| {
        let mut count = 0;
        levels
            .iter()
            .position(|&n| {
                count += n;
                count >= image.len() * percent / 100
            })
            .unwrap_or(255)
    };
    ensure!(
        percentile(98) - percentile(2) >= 36,
        "{name}: blank or low-contrast screenshot"
    );
    println!("{}", path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn perspective_of_the_oblique_ground_plane() -> Result<()> {
        let map = json!({"origin":[400, 300], "east":[480, 330], "south":[360, 360]});
        let [x, y] = floor(&map, -20, 10)?;
        assert!((x - 200.).abs() + (y - 300.).abs() < 0.01);
        assert!(floor(&Value::Null, 0, 0).is_err());
        Ok(())
    }

    #[test]
    fn refuse_hidden_clipped_or_ambiguous_stops() -> Result<()> {
        let row = json!({"x":250,"y":500,"w":24,"h":24,"stop":{"table":"adventure","id":"hair","item":2}});
        let screen = |rows: Value| {
            Screen::from_recording(
                &json!({"window":[800,600],"state":{"ui_nodes":rows}}).to_string(),
            )
        };
        assert!(visible(&screen(json!([row]))?, "hair", 2));
        assert!(!visible(&screen(json!([row]))?, "hair", 1));
        assert!(!visible(&screen(json!([row, row]))?, "hair", 2));
        for flag in ["hid", "center_clipped", "no_camera"] {
            let mut hidden = row.clone();
            hidden[flag] = true.into();
            assert!(!visible(&screen(json!([hidden]))?, "hair", 2));
        }
        Ok(())
    }
}
