//! Keep a film of the actual entities, including frames between HTTP replies.
use baylee_client_e2e::prelude::*;
use serde_json::json;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

fn rest(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

fn start(client: &Client) -> Result<()> {
    client.play_offline()?;
    client
        .devctl()
        .post("seed", &json!({"friends": 7, "me":"Mira"}))?;
    rest(700);
    if !client.screen()?.flag("/chat/drawer") {
        client.click(press("Header(Friends)"))?;
    }
    client.wait_until("contacts", |s| s.control("Find").is_some())?;
    rest(700);
    client.hover(at(340., 300.))?;
    Ok(())
}

fn burst(client: &Client) -> Result<()> {
    let before = Instant::now();
    for (kind, mention, text) in [
        ("whisper", false, "Hast du Zeit für eine Runde?"),
        ("team", false, "Ich bin bereit."),
        ("lobby", true, "Wer mischt?"),
        ("group", false, "Wir treffen uns um acht."),
        ("whisper", false, "Der Tisch ist offen. Kommst du dazu?"),
    ] {
        client.devctl().post(
            "seed",
            &json!({"friends":7, "me":"Mira",
            "arrivals":[{"kind":kind,"mention":mention,"text":text}]}),
        )?;
        rest(130);
    }
    ensure!(before.elapsed() < Duration::from_secs(2), "slow burst");
    rest(650);
    Ok(())
}

fn changed_pixels(
    before: &std::path::Path,
    after: &std::path::Path,
    stable: Rect,
) -> Result<usize> {
    let a = image::open(before)?.to_rgb8();
    let b = image::open(after)?.to_rgb8();
    ensure!(a.dimensions() == b.dimensions(), "film size changed");
    let mut changes = 0;
    for (x, y, p) in a.enumerate_pixels() {
        let point = (f32::from(u16::try_from(x)?), f32::from(u16::try_from(y)?));
        if stable.holds(point.0, point.1) && p != b.get_pixel(x, y) {
            changes += 1;
        }
    }
    Ok(changes)
}

#[test]
#[ignore = "opens a client window: cargo dev e2e contacts_solid"]
fn contacts_solid() {
    e2e::run_with(
        Launch::new().lang("de").env("BAYLEE_DEV_CONTACT_FILM", "1"),
        |client| {
            start(client)?;
            let film = client.dir().join("config/contacts.tsv");
            let offset = std::fs::read(&film)?.len();
            let start = Instant::now();
            for away in [true, false, true, false] {
                client
                    .devctl()
                    .post("seed", &json!({"friends":7,"me":"Mira","friend_away":away}))?;
                rest(440);
            }
            client
                .devctl()
                .post("seed", &json!({"friends":7,"me":"Mira","requests":true}))?;
            rest(650);
            let first = client.screenshot("request")?;
            let stable = client
                .screen()?
                .control("NewGroup")
                .expect("new group")
                .rect;
            client.click(press("Accept(\"1032\")"))?;
            rest(300);
            // Acknowledge the answer with the server's next snapshot.
            client
                .devctl()
                .post("seed", &json!({"friends":7,"me":"Mira"}))?;
            rest(650);
            client.click(press("Find"))?;
            for c in ["F", "r", "i", "e", "n", "d"] {
                client.type_text(c)?;
                rest(90);
            }
            ensure!(client.screen()?.at("/chat/field") == "Find");
            client
                .devctl()
                .post("seed", &json!({"portraits":{"1000":"still"}}))?;
            rest(800);
            let portrait = client.screenshot("portrait")?;
            for _ in 0..6 {
                client.press("Backspace")?;
            }
            client.press("Escape")?;
            rest(500);
            burst(client)?;
            let second = client.screenshot("burst")?;
            let pixels = changed_pixels(&first, &second, stable)?
                + changed_pixels(&first, &portrait, stable)?;
            eprintln!("changed pixels on New group = {pixels}");
            let reply = client
                .screen()?
                .controls()
                .iter()
                .find(|c| c.press.starts_with("Reply("))
                .cloned();
            let mut answered = false;
            if let Some(control) = &reply {
                let before = client.screen()?.at("/chat/composer").clone();
                client.click(press(&control.press))?;
                ensure!(client.screen()?.at("/chat/field") == "Reply");
                client.type_text("Bin dabei!")?;
                client.screenshot("answer")?;
                client.press("Enter")?;
                rest(650);
                let state = client.screen()?;
                answered = state.control(&control.press).is_none()
                    && state.at("/chat/field") != "Reply"
                    && state.at("/chat/composer/text") == &before["text"]
                    && state.at("/chat/composer/target") == &before["target"];
                answered &= state
                    .at("/chat/conversations")
                    .to_string()
                    .contains("Bin dabei!");
            }
            let card = client
                .screen()?
                .controls()
                .iter()
                .find(|c| c.press.starts_with("Open("))
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("no card to swipe"))?;
            let (x, y) = card.rect.centre();
            client.drag(at(x, y), at(x + 175., y))?;
            rest(750);
            let pushed = client.screen()?.control(&card.press).is_none();
            client.hover(at(340., 300.))?;
            std::thread::sleep(Duration::from_secs(20).saturating_sub(start.elapsed()));
            let log = std::fs::read_to_string(film)?;
            check(&log[offset..], answered, pushed)?;
            ensure!(pixels == 0, "stationary header changed");
            Ok(())
        },
    );
}

/// Reconstruct the expected path from the previous visible centre and the
/// layout's destination, including a change of destination during motion.
struct Track {
    from: f32,
    to: f32,
    elapsed: f32,
}

impl Track {
    fn check(&mut self, before: f32, next: f32, goal: f32, dt: f32) -> bool {
        if (self.to - goal).abs() > 0.5 {
            self.from = before;
            self.to = goal;
            self.elapsed = 0.;
        }
        self.elapsed += dt.min(0.033);
        let remaining = (1_f32 - self.elapsed / 0.18).max(0.).powi(3);
        let expected = self.to + (self.from - self.to) * remaining;
        (next - expected).abs() <= 0.5
    }
}

fn check(log: &str, reply: bool, pushed: bool) -> Result<()> {
    let mut previous: BTreeMap<&str, (&str, (f32, f32))> = BTreeMap::new();
    let mut paths = BTreeMap::new();
    let mut samples = 0;
    let mut changes = 0;
    let mut blanks = 0;
    let mut jumps = 0;
    let mut peak = 0_f32;
    let mut vertical = 0_f32;
    let mut frames = 0;
    for frame in log.split("@ ").skip(1) {
        let mut lines = frame.lines();
        let (_, dt) = lines
            .next()
            .and_then(|line| line.split_once(' '))
            .ok_or_else(|| anyhow::anyhow!("no frame time"))?;
        let dt: f32 = dt.parse()?;
        let mut current = BTreeMap::new();
        let mut visible = 0_usize;
        let mut folded = 0_usize;
        for line in lines {
            let parts: Vec<_> = line.split('\t').collect();
            if line.starts_with("folded-") {
                ensure!(parts.get(1) == Some(&"false"), "folded card still visible");
                folded += 1;
            }
            let [key, entity, x, y, w, h, goal] = parts[..] else {
                continue;
            };
            if !key.starts_with("row-") && !key.starts_with("notice-") && key != "Find" {
                continue;
            }
            visible += usize::from(key.starts_with("notice-"));
            let pos = (x.parse::<f32>()?, y.parse::<f32>()?);
            if w == "0" || h == "0" {
                blanks += 1;
            }
            let goal: f32 = goal.parse()?;
            if let Some(&(old, (ox, oy))) = previous.get(key) {
                changes += usize::from(old != entity);
                let delta = f32::hypot(pos.0 - ox, pos.1 - oy);
                peak = peak.max(delta);
                let dy = (pos.1 - oy).abs();
                vertical = vertical.max(dy);
                let path = paths.get_mut(key).expect("tracked last frame");
                let on_curve = Track::check(path, oy, pos.1, goal, dt);
                if key == "Find" && delta > 0.5 || !on_curve {
                    jumps += 1;
                }
                samples += usize::from(dy > 0.01);
            } else {
                blanks += usize::from(paths.contains_key(key));
                paths.insert(
                    key,
                    Track {
                        from: pos.1,
                        to: goal,
                        elapsed: 0.18,
                    },
                );
            }
            current.insert(key, (entity, pos));
        }
        for key in [
            "Find", "row-1000", "row-1001", "row-1002", "row-1003", "row-1004", "row-1005",
            "row-1006",
        ] {
            blanks += usize::from(!current.contains_key(key));
        }
        ensure!(
            visible >= folded && visible - folded <= 2,
            "more than two cards beside the drawer"
        );
        previous = current;
        frames += 1;
    }
    eprintln!(
        "frames={frames} replacements={changes} missing={blanks} jumps={jumps} moving_samples={samples} peak={peak:.2}px vertical={vertical:.2}px reply={reply} swipe={pushed}"
    );
    ensure!(
        frames > 100 && samples > 0 && changes == 0 && blanks == 0 && jumps == 0 && reply && pushed
    );
    Ok(())
}
