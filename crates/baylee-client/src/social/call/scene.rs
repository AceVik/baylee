//! Development pictures of a call, without a microphone, a camera or a line.
use super::state::{Call, Calls, End, Line, Press, Side, Size, Stage};
use crate::social::SocialHost;
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::time::Duration;

#[derive(serde::Deserialize)]
struct Scene {
    /// `incoming`, `incoming-video`, `outgoing`, `voice`, `muted`, `mending`,
    /// `video`, `video-full`, `video-off`, `busy`, `nobody`, `none`.
    call: String,
}

/// Stands in for the glue, so that the pictures answer their buttons.
fn answer(mut pressed: MessageReader<Press>, mut calls: ResMut<Calls>) {
    for press in pressed.read() {
        let calls = &mut *calls;
        let Some(call) = calls.call.as_mut() else {
            continue;
        };
        match press {
            Press::Take { film } => {
                call.stage = Stage::Talking;
                call.film = *film;
                call.since = Some(web_time::Instant::now());
                calls.size = if *film { Size::Window } else { Size::Bar };
            }
            Press::Decline | Press::HangUp => call.stage = Stage::Over(End::HungUp),
            Press::Mute(off) => call.own.muted = *off,
            Press::Camera(on) => {
                call.own.camera = *on;
                call.own.picture = None;
            }
            Press::Ring { .. } | Press::Device(..) | Press::Listen(_) => (),
        }
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(Update, answer.after(super::press));
}

/// A person before a wall, as a camera would see them.
fn sitter(wall: [f32; 3], shirt: [f32; 3], side: f32) -> Image {
    const W: u32 = 640;
    const H: u32 = 360;
    let mut data = Vec::with_capacity((W * H * 4) as usize);
    #[allow(clippy::cast_precision_loss)] // a picture's pixels
    for y in 0..H {
        for x in 0..W {
            let (u, v) = (x as f32 / H as f32 - side, y as f32 / H as f32);
            let inside = |cx: f32, cy: f32, rx: f32, ry: f32| {
                ((u - cx) / rx).powi(2) + ((v - cy) / ry).powi(2) < 1.
            };
            let light = 1.15 - 0.5 * v - 0.25 * (u - 0.3).abs();
            let rgb = if inside(0., 0.33, 0.135, 0.17) && !inside(0., 0.48, 0.118, 0.22) {
                [0.20, 0.13, 0.09]
            } else if inside(0., 0.43, 0.115, 0.155) {
                [0.86, 0.66, 0.52]
            } else if inside(0., 0.60, 0.055, 0.10) {
                [0.78, 0.58, 0.45]
            } else if inside(0., 1.02, 0.34, 0.37) {
                shirt
            } else {
                wall.map(|c| c * light)
            };
            data.extend(rgb.map(|c| {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                {
                    (c.clamp(0., 1.) * 255.) as u8
                }
            }));
            data.push(255);
        }
    }
    Image::new(
        Extent3d {
            width: W,
            height: H,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub(crate) fn stage(body: &str, commands: &mut Commands) {
    let Ok(scene) = serde_json::from_str::<Scene>(body) else {
        return;
    };
    commands.queue(move |world: &mut World| {
        let handle = world
            .get_resource::<SocialHost>()
            .and_then(SocialHost::machine)
            .and_then(|m| m.contacts().friends.first())
            .map_or_else(|| "Mira#1000".to_owned(), |f| f.person.handle.clone());
        let Some(mut images) = world.get_resource_mut::<Assets<Image>>() else {
            return;
        };
        let theirs = images.add(sitter([0.42, 0.50, 0.58], [0.30, 0.24, 0.50], 0.9));
        let own = images.add(sitter([0.55, 0.44, 0.33], [0.20, 0.36, 0.30], 0.86));
        let mut call = Call {
            tag: handle
                .rsplit_once('#')
                .map_or_else(String::new, |(_, tag)| tag.to_owned()),
            handle,
            stage: Stage::Talking,
            film: false,
            since: web_time::Instant::now().checked_sub(Duration::from_secs(247)),
            quality: super::state::Quality::default(),
            theirs: Side {
                level: 0.5,
                ..default()
            },
            own: Side::default(),
            deaf: false,
            blind: false,
        };
        let mut size = Size::Window;
        match scene.call.as_str() {
            "incoming" => call.stage = Stage::Incoming,
            "incoming-video" => {
                call.stage = Stage::Incoming;
                call.film = true;
            }
            "outgoing" => call.stage = Stage::Outgoing { rings: true },
            "voice" => (),
            "muted" => {
                call.own.muted = true;
                call.quality.line = Line::Weak;
            }
            "mending" => {
                call.stage = Stage::Mending;
                call.quality.line = Line::VeryWeak;
            }
            "busy" => call.stage = Stage::Over(End::Busy),
            "declined" => call.stage = Stage::Over(End::Declined),
            "lost" => call.stage = Stage::Over(End::Lost),
            "nobody" => call.stage = Stage::Over(End::Nobody),
            "video" | "video-full" | "video-off" => {
                call.film = true;
                call.own.picture = Some(own);
                if scene.call == "video-off" {
                    call.theirs.muted = true;
                } else {
                    call.theirs.picture = Some(theirs);
                }
                if scene.call == "video-full" {
                    size = Size::Full;
                }
            }
            _ => {
                world.resource_mut::<Calls>().call = None;
                return;
            }
        }
        let mut calls = world.resource_mut::<Calls>();
        calls.call = Some(call);
        calls.size = size;
    });
}
