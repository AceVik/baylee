//! The harness's own pointer as somebody watching sees it: it travels instead
//! of jumping, and it is drawn, since the desktop's cursor stays with the
//! person at the machine.
//!
//! - `POST /pointer/glide {"x":100,"y":200,"ms":900}` answers on arrival.
//! - `POST /pointer/draw {"on":true}` draws it on top of everything, and
//!   keeps a passive window above the others while it is drawn.

use super::{DevControl, Job, aim_cursor, field};
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::window::{CursorMoved, PrimaryWindow, WindowEvent};
use std::collections::VecDeque;

/// Where the pointer is on its way to, and whether it is drawn.
#[derive(Resource, Default)]
pub(super) struct Hand {
    waiting: VecDeque<Job>,
    travels: Option<Travel>,
    drawn: bool,
}

impl Hand {
    /// Whether somebody watches this run: the pointer is drawn for them.
    pub(super) fn watched(&self) -> bool {
        self.drawn
    }
}

struct Travel {
    from: Vec2,
    to: Vec2,
    since: f32,
    takes: f32,
    job: Job,
}

/// The drawn arrow.
#[derive(Component)]
struct Arrow;

pub(super) fn install(app: &mut App) {
    app.init_resource::<Hand>()
        .add_systems(
            PreUpdate,
            travel
                .after(super::pump)
                .before(crate::lobby::scenery::SceneryInput),
        )
        .add_systems(Update, draw);
}

/// Takes a `/pointer/glide` or `/pointer/draw` request.
pub(super) fn enqueue(commands: &mut Commands, job: Job) {
    commands.queue(move |world: &mut World| {
        let Some(mut hand) = world.get_resource_mut::<Hand>() else {
            return;
        };
        if job.path == "/pointer/draw" {
            hand.drawn = field(&job.body, "on") != Some("false");
            let _ = job
                .reply
                .send(format!("{{\"ok\":true,\"drawn\":{}}}", hand.drawn));
        } else {
            hand.waiting.push_back(job);
        }
    });
}

/// The share of the way after this share of the time: slow at both ends.
fn eased(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn travel(
    time: Res<Time<Real>>,
    mut hand: ResMut<Hand>,
    mut control: ResMut<DevControl>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    mut moves: MessageWriter<CursorMoved>,
    mut window_events: MessageWriter<WindowEvent>,
) {
    if hand.travels.is_none()
        && let Some(job) = hand.waiting.pop_front()
    {
        let number = |key| field(&job.body, key).and_then(|v| v.parse::<f32>().ok());
        let (Some(x), Some(y)) = (number("x"), number("y")) else {
            let _ = job
                .reply
                .send("{\"error\":\"x and y have to be numbers\"}".to_string());
            return;
        };
        let to = Vec2::new(x, y);
        hand.travels = Some(Travel {
            from: control.virtual_cursor.unwrap_or(to),
            to,
            since: 0.0,
            takes: number("ms").unwrap_or(600.0).clamp(1.0, 10_000.0) / 1000.0,
            job,
        });
    }
    let Ok((entity, mut window)) = windows.single_mut() else {
        return;
    };
    let Some(way) = &mut hand.travels else {
        return;
    };
    // A long frame is a pause on the way and not a jump.
    way.since += time.delta_secs().min(0.05);
    let at = way.from.lerp(way.to, eased(way.since / way.takes));
    aim_cursor(at, entity, &mut window, &mut moves, &mut window_events);
    control.virtual_cursor = Some(at);
    if way.since >= way.takes
        && let Some(way) = hand.travels.take()
    {
        let _ = way
            .job
            .reply
            .send(format!("{{\"ok\":true,\"x\":{},\"y\":{}}}", at.x, at.y));
    }
}

/// The arrow's outline in logical pixels, its tip at the origin.
const OUTLINE: [(f32, f32); 7] = [
    (0.0, 0.0),
    (0.0, 21.0),
    (4.9, 16.6),
    (8.0, 23.9),
    (11.4, 22.4),
    (8.4, 15.3),
    (15.0, 15.3),
];
/// The white line round it, the picture's size, and its pixels per logical
/// one.
const LINE: f32 = 1.8;
const SIZE: (f32, f32) = (20.0, 29.0);
const FINE: f32 = 4.0;

/// How far a point lies outside the arrow; negative inside.
fn off(p: Vec2) -> f32 {
    let corner = |i: usize| Vec2::from(OUTLINE[i % OUTLINE.len()]);
    let mut nearest = f32::MAX;
    let mut inside = false;
    for i in 0..OUTLINE.len() {
        let (a, b) = (corner(i), corner(i + 1));
        let along = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        nearest = nearest.min(p.distance(a.lerp(b, along)));
        if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
            inside = !inside;
        }
    }
    if inside { -nearest } else { nearest }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // colours and a small picture
fn arrow() -> Image {
    let (wide, high) = ((SIZE.0 * FINE) as u32, (SIZE.1 * FINE) as u32);
    let mut data = Vec::with_capacity((wide * high * 4) as usize);
    for y in 0..high {
        for x in 0..wide {
            #[allow(clippy::cast_precision_loss)] // a small picture's pixel
            let at = (Vec2::new(x as f32, y as f32) + 0.5) / FINE - LINE;
            let off = off(at);
            let cover = |edge: f32| ((edge - off) * FINE + 0.5).clamp(0.0, 1.0);
            let white = (1.0 - cover(0.0)) * 255.0;
            data.extend([white as u8, white as u8, white as u8]);
            data.push((cover(LINE) * 255.0) as u8);
        }
    }
    Image::new(
        Extent3d {
            width: wide,
            height: high,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn draw(
    mut commands: Commands,
    hand: Res<Hand>,
    control: Res<DevControl>,
    scale: Option<Res<UiScale>>,
    images: Option<ResMut<Assets<Image>>>,
    mut arrows: Query<(Entity, &mut Node), With<Arrow>>,
) {
    let Some(at) = control.virtual_cursor.filter(|_| hand.drawn) else {
        for (old, _) in &arrows {
            commands.entity(old).despawn();
        }
        return;
    };
    let scale = scale.map_or(1.0, |scale| scale.0.max(0.01));
    let (left, top) = (px(at.x / scale - LINE), px(at.y / scale - LINE));
    if let Ok((_, mut node)) = arrows.single_mut() {
        if (node.left, node.top) != (left, top) {
            (node.left, node.top) = (left, top);
        }
        return;
    }
    let Some(mut images) = images else {
        return;
    };
    commands.spawn((
        Arrow,
        ImageNode::new(images.add(arrow())),
        Node {
            position_type: PositionType::Absolute,
            left,
            top,
            width: px(SIZE.0),
            height: px(SIZE.1),
            ..default()
        },
        GlobalZIndex(i32::MAX),
        Pickable::IGNORE,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrow_is_dark_inside_and_ends_in_a_white_line() {
        assert!(off(Vec2::new(4.0, 10.0)) < 0.0);
        assert!(off(Vec2::new(12.0, 5.0)) > LINE);
        let edge = off(Vec2::new(-1.0, 10.0));
        assert!((edge - 1.0).abs() < 1e-3, "{edge}");
    }

    #[test]
    fn a_glide_starts_and_ends_slowly() {
        let ends = [0.0, 1.0, 2.0].map(|at| eased(at).to_bits());
        assert_eq!(ends, [0.0_f32, 1.0, 1.0].map(f32::to_bits));
        assert!(eased(0.1) < 0.1 && eased(0.9) > 0.9);
    }
}
