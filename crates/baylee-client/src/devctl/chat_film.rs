//! Frame-by-frame observations of the offline chat fixture. Polling /state
//! misses precisely the one-frame gaps this test is looking for.

use super::{Screenshot, ScreenshotCaptured};
use crate::social::{
    SocialHost,
    rows::ChatRow,
    window::{ChatPress, Part},
};
use baylee_client_core::social::{Effect, Intent, Target};
use baylee_protocol::social::{Down, Presence, Shown, Up, Why};
use bevy::prelude::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Resource, Default)]
pub(super) struct Film {
    event: String,
    frame: usize,
    samples: usize,
    previous: BTreeMap<String, Sample>,
    curves: BTreeMap<Entity, (f32, f32, f32)>,
    glides: usize,
    faults: Vec<Value>,
    pending: Option<(u32, String)>,
    maximum: f32,
    wheel: f32,
    visible: usize,
    anchor: Option<(String, f32)>,
    drift: f32,
    pixels: Pixels,
}

#[derive(Clone, Copy)]
struct Sample {
    entity: Entity,
    child: Option<Entity>,
    y: f32,
    x: f32,
    size: Vec2,
}

impl Film {
    pub(super) fn request(&mut self, body: &str, host: Option<&mut SocialHost>) -> Option<String> {
        if !body.contains("chat_film") {
            return None;
        }
        let value: Value = serde_json::from_str(body).ok()?;
        let event = value["chat_film"].as_str()?;
        let Some(machine) = host
            .and_then(|h| h.machine.as_mut())
            .filter(|m| m.me().gateway.is_empty())
        else {
            return Some(json!({"error":"offline chat required"}).to_string());
        };
        let mut rng = crate::social::OsEntropy;
        let now = crate::social::now_ms();
        match event {
            "start" => {
                *self = Self::default();
                self.pixels.running = true;
            }
            "drain" => {
                self.pixels.running = false;
                return Some(json!({"pending":self.pixels.pending}).to_string());
            }
            "stop" => return Some(self.stop()),
            "offline" | "online" => {
                let status = if event == "online" {
                    Shown::Online
                } else {
                    Shown::Offline
                };
                let _ = machine.on_frame(
                    Down::Presence {
                        tag: "1000".into(),
                        presence: Presence {
                            status,
                            place: None,
                        },
                    },
                    now,
                    &mut rng,
                );
            }
            "send" => {
                machine.composer_mut().set_target(Target::Global);
                if machine.composer().text().is_empty() {
                    machine.composer_mut().typed("Ich bringe die Würfel mit.");
                }
                self.pending = machine
                    .act(Intent::Submit, now, &mut rng)
                    .iter()
                    .find_map(|e| match e {
                        Effect::Up(Up::Global { req, id, .. }) => Some((*req, id.clone())),
                        _ => None,
                    });
            }
            "accepted" => {
                let Some((req, id)) = self.pending.take() else {
                    return Some(json!({"error":"no pending line"}).to_string());
                };
                let _ = machine.on_frame(Down::Sent { req, id, at: now }, now, &mut rng);
            }
            "incoming" => {
                let _ = machine.on_frame(
                    Down::Global {
                        id: uuid::Uuid::now_v7().to_string(),
                        at: now,
                        from: baylee_protocol::social::Sender {
                            tag: "1000".into(),
                            handle: "Juniper#1000".into(),
                            guest: false,
                            device: "seed".into(),
                        },
                        body: json!({"text":"Der Tisch am Fenster ist frei!"}).to_string(),
                    },
                    now,
                    &mut rng,
                );
            }
            "refused" => {
                let Some((req, _)) = self.pending.take() else {
                    return Some(json!({"error":"no pending line"}).to_string());
                };
                let _ = machine.on_frame(
                    Down::Refused {
                        req: Some(req),
                        why: Why::NotMember,
                        missing: vec![],
                        extra: vec![],
                        message: None,
                    },
                    now,
                    &mut rng,
                );
            }
            _ => {}
        }
        event.clone_into(&mut self.event);
        Some(json!({"ok":true}).to_string())
    }

    fn stop(&mut self) -> String {
        let report = json!({
            "frames": self.frame, "samples": self.samples, "glides": self.glides,
            "ink": self.visible, "captures": self.pixels.captures,
            "changed_pixels": self.pixels.changes, "tooltip_pixels": self.pixels.tooltip,
            "anchor_px": self.drift, "wheel_px": self.wheel, "max_px": self.maximum,
            "faults": self.faults
        });
        *self = Self::default();
        report.to_string()
    }

    fn fault(&mut self, key: &str, reason: &str, distance: f32) {
        self.maximum = self.maximum.max(distance);
        if self.faults.len() < 8192 {
            self.faults
                .push(json!([self.frame, self.event, key, reason, distance]));
        }
    }
}

/// Sample the lobby disc, title, minimise and close on each rendered frame.
/// Skip the resize itself, which replaces the window surface. Their position
/// relative to the bottom left stays the same on both test viewports.
#[derive(Default)]
struct Pixels {
    running: bool,
    pending: usize,
    captures: usize,
    changes: usize,
    tooltip: usize,
    reference: Option<Vec<u8>>,
}

impl Pixels {
    fn compare(&mut self, image: &Image, search: bool) -> Option<usize> {
        let w = usize::try_from(image.width()).ok()?;
        let h = usize::try_from(image.height()).ok()?;
        let data = image.data.as_ref()?;
        if !matches!((w, h), (1440, 900) | (1366, 768)) || data.len() != 4 * w * h {
            return None;
        }
        // The Search hint opens 8 px below the tools and lifts 4 px on
        // entry. Its shadow can reach the lower edge of the two buttons.
        // Count that band separately while the pointer presses Search.
        // Compare all of the title strip even during that press.
        let mut strip = Vec::with_capacity(192 * 32 * 4);
        for line in data.chunks_exact(w * 4).skip(h - 443).take(32) {
            strip.extend_from_slice(&line[78 * 4..206 * 4]);
            strip.extend_from_slice(&line[579 * 4..643 * 4]);
        }
        let mut count = 0;
        if let Some(first) = &self.reference {
            for (i, (a, b)) in first
                .as_chunks::<4>()
                .0
                .iter()
                .zip(strip.as_chunks::<4>().0)
                .enumerate()
            {
                if a != b {
                    if search && i / 192 >= 24 && i % 192 >= 128 {
                        self.tooltip += 1;
                    } else {
                        count += 1;
                    }
                }
            }
        }
        self.reference.get_or_insert(strip);
        self.changes += count;
        self.captures += 1;
        Some(count)
    }
}

pub(super) fn sample(mut commands: Commands, mut film: ResMut<Film>) {
    if !film.pixels.running || film.event == "resize" || film.frame >= 10000 {
        return;
    }
    if film.pixels.pending >= 4 {
        film.fault("tools", "readback stalled", 0.);
        return;
    }
    film.pixels.pending += 1;
    let frame = film.frame;
    let event = film.event.clone();
    commands.spawn(Screenshot::primary_window()).observe(
        move |shot: On<ScreenshotCaptured>, mut film: ResMut<Film>| {
            if film.pixels.pending == 0 {
                return;
            }
            film.pixels.pending -= 1;
            let changed = film.pixels.compare(&shot.image, event == "search");
            if changed != Some(0) && film.faults.len() < 8192 {
                film.faults
                    .push(json!([frame, event, "tools", "changed pixels", changed]));
            }
        },
    );
}

type Geometry<'a> = (
    Entity,
    &'a ComputedNode,
    &'a UiGlobalTransform,
    Option<&'a Children>,
);

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn record(
    mut film: ResMut<Film>,
    parts: Query<(&Part, &UiGlobalTransform, &ComputedNode)>,
    children: Query<&Children>,
    words: Query<(&Text, &bevy::text::TextLayoutInfo, &ComputedNode)>,
    rows: Query<(&ChatRow, Geometry)>,
    controls: Query<(&ChatPress, Geometry)>,
    targets: Query<Ref<crate::social::window::movement::Destination>>,
    arrivals: Query<&crate::social::window::list::Arrive>,
    time: Res<Time>,
) {
    if film.event.is_empty() || film.frame >= 10000 {
        return;
    }
    film.frame += 1;
    let Some((mid, height)) = parts.iter().find_map(|(part, at, node)| {
        (*part == Part::List).then_some((at.translation.y, node.size().y))
    }) else {
        film.fault("list", "absent", 0.);
        return;
    };
    let mut next = BTreeMap::new();
    let mut take = |key: String, (entity, node, at, children): Geometry| {
        let rise = arrivals.get(entity).map_or(0., |a| {
            a.rise * (1. - a.progress).powi(3) / node.inverse_scale_factor()
        });
        let y = at.translation.y
            - if key.starts_with("line:") {
                mid + rise
            } else {
                0.
            };
        next.insert(
            key,
            Sample {
                entity,
                child: children.and_then(|c| c.first().copied()),
                y,
                x: at.translation.x,
                size: node.size(),
            },
        );
    };
    for (row, geometry) in &rows {
        let key = format!("line:{}", row.key.id);
        let (entity, node, at, _) = geometry;
        if (at.translation.y - mid).abs() + node.size().y * 0.5 < height * 0.5 {
            film.visible += 1;
            // Each message has a paragraph made of spans. A name or an
            // icon alone is not proof that the paragraph has been laid out.
            let ink = children
                .iter_descendants(entity)
                .filter_map(|e| words.get(e).ok())
                .any(|(text, info, size)| {
                    text.0.is_empty() && !info.glyphs.is_empty() && size.size().x > 0.
                });
            if !ink {
                film.fault(&key, "no ink", 0.);
            }
        }
        take(key, geometry);
    }
    if rows.is_empty() {
        film.fault("list", "empty", 0.);
    }
    for (press, geometry) in &controls {
        if matches!(
            press,
            ChatPress::Tab(_)
                | ChatPress::Close
                | ChatPress::Search
                | ChatPress::Send
                | ChatPress::Field
        ) {
            take(format!("{press:?}"), geometry);
        }
    }
    if film.event == "wheel" {
        film.anchor = next
            .iter()
            .filter(|(k, _)| k.starts_with("line:"))
            .min_by(|a, b| a.1.y.abs().total_cmp(&b.1.y.abs()))
            .map(|(k, s)| (k.clone(), s.y));
    } else if matches!(film.event.as_str(), "reading" | "resize")
        && let Some((key, y)) = &film.anchor
        && let Some(row) = next.get(key)
    {
        let drift = (row.y - y).abs();
        film.drift = film.drift.max(drift);
        if drift > 0.5 {
            film.fault("anchor", "drift", drift);
        }
    }
    let previous = std::mem::take(&mut film.previous);
    for (key, now) in &next {
        film.samples += 1;
        if now.size.min_element() <= 0.0 {
            film.fault(key, "unlaid", 0.);
        }
        let Some(old) = previous.get(key) else {
            continue;
        };
        if old.entity != now.entity {
            film.fault(key, "replaced", 0.);
        } else if old.child != now.child {
            film.fault(key, "child replaced", 0.);
        }
        let mut expected = old.y;
        if let Ok(dest) = targets.get(now.entity)
            && dest.is_changed()
        {
            film.glides += 1;
            film.curves.insert(now.entity, (old.y, dest.0, 0.));
        } else if let Some((from, to, t)) = film.curves.get_mut(&now.entity) {
            *t = (*t + time.delta_secs() / 0.18).min(1.);
            expected = *to + (*from - *to) * (1. - *t).powi(3);
            if *t >= 1. {
                film.curves.remove(&now.entity);
            }
        }
        let dy = (expected - now.y).abs();
        let dx = (old.x - now.x).abs();
        let line = key.starts_with("line:");
        if line && film.event == "wheel" {
            film.wheel = film.wheel.max((old.y - now.y).abs());
        }
        if line && matches!(film.event.as_str(), "wheel" | "search") {
            continue;
        }
        if !line && matches!(film.event.as_str(), "resize" | "search") {
            continue;
        }
        let delta = if line {
            dy
        } else {
            dx.max(dy).max((now.size - old.size).abs().max_element())
        };
        if delta > 0.5 {
            film.fault(key, "jump", delta);
        }
    }
    // The full page evicts exactly as many *oldest* messages as it admits.
    // A one-frame loss without an actual replacement is always a fault.
    let additions = next
        .keys()
        .filter(|k| k.starts_with("line:") && !previous.contains_key(*k))
        .count();
    let mut before: Vec<_> = previous
        .iter()
        .filter(|(k, _)| k.starts_with("line:"))
        .collect();
    before.sort_unstable_by(|a, b| a.1.y.total_cmp(&b.1.y));
    for key in previous.keys().filter(|k| !next.contains_key(*k)) {
        let evicted = before.iter().take(additions).any(|(old, _)| *old == key);
        if !(evicted || key.starts_with("line:") && film.event == "search") {
            film.fault(key, "missing", 0.);
        }
    }
    film.previous = next;
}
