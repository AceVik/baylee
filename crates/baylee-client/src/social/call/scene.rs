//! Development pictures of a call, without a microphone, a camera or a line.
use super::state::{
    Blind, Call, Calls, Device, Devices, End, Flow, Line, Press, Side, Size, Stage,
};
use crate::social::{
    SocialHost,
    media::{Film, Glass, Picture, Screen},
    window,
};
use bevy::prelude::*;
use std::time::Duration;

#[derive(serde::Deserialize)]
struct Scene {
    /// One of the names in [`set`], `lines` for what calls leave in a
    /// conversation, and `none` to end it.
    call: String,
    /// What hangs from the call: `line`, `devices`, `microphones`.
    sheet: Option<String>,
}

/// A picture was asked for: from then on [`answer`] stands in for the glue.
/// Until then a driven client calls like any other.
#[derive(Resource)]
pub(in crate::social) struct Staged;

/// Stands in for the glue, so that the pictures answer their buttons. The
/// microphone's level is made up too.
fn answer(
    mut pressed: MessageReader<Press>,
    mut calls: ResMut<Calls>,
    mut devices: ResMut<Devices>,
    time: Res<Time<Real>>,
    mut pictures: Local<Option<Handle<Film>>>,
) {
    if devices.level.is_some() {
        let t = time.elapsed_secs();
        devices.level = Some((0.45 + 0.3 * (t * 5.).sin() + 0.2 * (t * 13.).sin()).clamp(0., 1.));
    }
    for press in pressed.read() {
        let calls = &mut *calls;
        match press {
            Press::Listen(on) => devices.level = on.then_some(0.),
            Press::Ring { tag, film } if !calls.busy() => {
                let call = made_up(format!("Mira#{tag}"), *film);
                calls.call = Some(Call {
                    stage: Stage::Outgoing { rings: false },
                    since: None,
                    ..call
                });
            }
            _ => (),
        }
        let Some(call) = calls.call.as_mut() else {
            continue;
        };
        match press {
            Press::Take { film } => {
                call.stage = Stage::Talking;
                call.own.camera = *film;
                call.since = Some(web_time::Instant::now());
            }
            Press::Decline | Press::HangUp => call.stage = Stage::Over(End::HungUp),
            Press::Mute(off) => call.own.muted = *off,
            Press::Camera(on) => {
                call.own.camera = *on;
                if *on {
                    call.own.picture = pictures.take();
                } else if call.own.picture.is_some() {
                    *pictures = call.own.picture.take();
                }
            }
            _ => (),
        }
    }
}

pub(super) fn install(app: &mut App) {
    app.add_systems(
        Update,
        answer.after(super::press).run_if(resource_exists::<Staged>),
    );
}

/// The devices of a desk that nobody sits at.
fn devices() -> Devices {
    let device = |id: &str, name: &str| Device {
        id: id.into(),
        name: name.into(),
    };
    Devices {
        microphones: vec![
            device("m1", "MacBook Pro Microphone"),
            device("m2", "Shure MV7+"),
            device("m3", "Sennheiser Momentum True Wireless 4 (Hands-free)"),
        ],
        speakers: vec![
            device("s1", "MacBook Pro Speakers"),
            device("s2", "PG32UCDMR"),
        ],
        cameras: vec![device("c1", "FaceTime HD Camera")],
        ..default()
    }
}

fn made_up(handle: String, film: bool) -> Call {
    Call {
        tag: handle
            .rsplit_once('#')
            .map_or_else(String::new, |(_, tag)| tag.to_owned()),
        handle,
        stage: Stage::Talking,
        film,
        since: web_time::Instant::now().checked_sub(Duration::from_secs(247)),
        quality: super::state::Quality {
            line: Line::Good,
            trip: Some(Duration::from_millis(38)),
            loss: Some(0.002),
            comes: film.then_some(Flow {
                width: 1280,
                height: 720,
                rate: 30.,
                kbit: 1450,
            }),
            goes: film.then_some(Flow {
                width: 960,
                height: 540,
                rate: 30.,
                kbit: 900,
            }),
            relayed: false,
        },
        theirs: Side {
            level: 0.5,
            ..default()
        },
        own: Side::default(),
        deaf: false,
        blind: None,
    }
}

/// Two who see each other. None without anything that draws.
fn pictures(world: &mut World) -> Option<(Handle<Film>, Handle<Film>)> {
    if !world.contains_resource::<Assets<Film>>() {
        return None;
    }
    world.resource_scope(|world, mut films: Mut<Assets<Film>>| {
        let mut images = world.get_resource_mut::<Assets<Image>>()?;
        let glass = &mut Glass {
            images: &mut images,
            films: &mut films,
        };
        let (mut theirs, mut own) = (None, None);
        let sits = sitter([0.42, 0.50, 0.58], [0.30, 0.24, 0.50], 0.9);
        Screen::put(&mut theirs, sits, glass);
        let sits = sitter([0.55, 0.44, 0.33], [0.20, 0.36, 0.30], 0.86);
        Screen::mirror(&mut own, sits, glass);
        Some((theirs?.film().clone(), own?.film().clone()))
    })
}

/// A person before a wall, as a camera would see them.
fn sitter(wall: [f32; 3], shirt: [f32; 3], side: f32) -> Picture {
    const W: u32 = 640;
    const H: u32 = 360;
    let mut rgb = Vec::with_capacity((W * H) as usize);
    #[allow(clippy::cast_precision_loss)] // a picture's pixels
    for y in 0..H {
        for x in 0..W {
            let (u, v) = (x as f32 / H as f32 - side, y as f32 / H as f32);
            let inside = |cx: f32, cy: f32, rx: f32, ry: f32| {
                ((u - cx) / rx).powi(2) + ((v - cy) / ry).powi(2) < 1.
            };
            let light = 1.15 - 0.5 * v - 0.25 * (u - 0.3).abs();
            let here = if inside(0., 0.33, 0.135, 0.17) && !inside(0., 0.48, 0.118, 0.22) {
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
            rgb.push(Vec3::from(here).clamp(Vec3::ZERO, Vec3::ONE));
        }
    }
    let light = |rgb: Vec3| rgb.dot(Vec3::new(0.2126, 0.7152, 0.0722));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = |value: f32| value.round() as u8;
    let mut nv12: Vec<u8> = rgb.iter().map(|c| byte(16. + 219. * light(*c))).collect();
    for y in (0..H).step_by(2) {
        for x in (0..W).step_by(2) {
            let here = rgb[(y * W + x) as usize];
            let light = light(here);
            let (blue, red) = ((here.z - light) / 1.8556, (here.x - light) / 1.5748);
            nv12.extend([blue, red].map(|part| byte(128. + 224. * part)));
        }
    }
    Picture {
        ms: 0,
        size: (W, H),
        nv12,
    }
}

pub(crate) fn stage(body: &str, commands: &mut Commands) {
    let Ok(scene) = serde_json::from_str::<Scene>(body) else {
        return;
    };
    commands.queue(move |world: &mut World| set(world, &scene));
}

/// The lines that calls leave in the conversation with the first friend, each
/// way, with a picture and without.
fn lines(world: &mut World) {
    use baylee_client_core::social::{Body, ChatView};
    use baylee_protocol::social::{Conv, Person};
    world.resource_scope(|world, mut host: Mut<SocialHost>| {
        let Some(m) = host.machine.as_mut() else {
            return;
        };
        let me = Person {
            tag: m.me().tag.clone(),
            handle: m.me().handle.clone(),
            guest: false,
        };
        let Some(friend) = m.contacts().friends.first().map(|f| f.person.clone()) else {
            return;
        };
        let Some(conv) = Conv::dm(&me.tag, &friend.tag) else {
            return;
        };
        let now = crate::social::now_ms();
        let text = |text: &str| Body {
            text: text.into(),
            ..default()
        };
        for (i, (from, body)) in [
            (&friend, text("Hast du kurz Zeit?")),
            (&friend, Body::of_a_missed_call(false)),
            (&me, text("War gerade am Tisch. Ich rufe an.")),
            (&me, Body::of_a_missed_call(true)),
            (&friend, Body::of_a_missed_call(true)),
        ]
        .into_iter()
        .enumerate()
        {
            let at = now - 300_000 + i as u64 * 50_000;
            m.file_seeded_body(&conv, from, &body, at, &uuid::Uuid::now_v7().to_string());
        }
        host.act(baylee_client_core::social::Intent::NoticeSeen);
        let mut ui = world.resource_mut::<crate::social::ChatUi>();
        ui.open = true;
        ui.minimised = false;
        ui.drawer = false;
        ui.sheet = None;
        window::select(&mut host, &mut ui, ChatView::With(conv));
        ui.typing = false;
        ui.follow = true;
    });
}

fn set(world: &mut World, scene: &Scene) {
    if !world.contains_resource::<Staged>() {
        world.insert_resource(Staged);
        world.insert_resource(devices());
        world.resource_mut::<Calls>().ready = true;
    }
    let handle = world
        .get_resource::<SocialHost>()
        .and_then(SocialHost::machine)
        .and_then(|m| m.contacts().friends.first())
        .map_or_else(|| "Mira#1000".to_owned(), |f| f.person.handle.clone());
    if scene.call == "lines" {
        world.resource_mut::<Calls>().call = None;
        lines(world);
        return;
    }
    let Some((theirs, own)) = pictures(world) else {
        return;
    };
    let name = scene.call.as_str();
    let film = name.contains("video");
    let mut call = made_up(handle, film);
    let mut size = Size::Window;
    if film {
        call.own.camera = true;
        call.own.picture = Some(own);
        call.theirs.camera = true;
        call.theirs.picture = Some(theirs);
    }
    match name {
        "incoming" | "incoming-video" => {
            call.stage = Stage::Incoming;
            call.own = Side::default();
            call.theirs = Side::default();
        }
        "outgoing" => call.stage = Stage::Outgoing { rings: true },
        "outgoing-video" => {
            call.stage = Stage::Outgoing { rings: true };
            call.theirs = Side::default();
        }
        "voice" | "video" => (),
        // Taken, and the two are not connected yet.
        "joining" | "video-joining" => {
            call.since = None;
            call.theirs = Side::default();
        }
        "muted" | "video-muted" => {
            call.own.muted = true;
            call.quality.line = Line::Weak;
        }
        "deaf" => {
            call.deaf = true;
            call.blind = Some(Blind::Camera);
        }
        "mending" | "video-mending" => {
            call.stage = Stage::Mending;
            call.quality.line = Line::VeryWeak;
        }
        // Their camera is off, and only one's own picture is there.
        "video-off" => {
            call.theirs.camera = false;
            call.theirs.picture = None;
            call.theirs.muted = true;
        }
        "video-held" => {
            call.theirs.held = true;
            call.quality = super::state::Quality {
                line: Line::VeryWeak,
                trip: Some(Duration::from_millis(412)),
                loss: Some(0.14),
                relayed: true,
                comes: None,
                ..call.quality
            };
        }
        "video-bar" => size = Size::Bar,
        "video-full" => size = Size::Full,
        "ended" => call.stage = Stage::Over(End::HungUp),
        "busy" => call.stage = Stage::Over(End::Busy),
        "declined" => call.stage = Stage::Over(End::Declined),
        "lost" => call.stage = Stage::Over(End::Lost),
        "nobody" => call.stage = Stage::Over(End::Nobody),
        "missed" => call.stage = Stage::Over(End::Missed),
        _ => {
            world.resource_mut::<Calls>().call = None;
            return;
        }
    }
    let mut calls = world.resource_mut::<Calls>();
    calls.call = Some(call);
    calls.size = size;
    let mut placed = world.resource_mut::<super::Placed>();
    placed.over = 0.;
    placed.sheet = match scene.sheet.as_deref() {
        Some("line") => Some(super::Sheet::Line),
        Some("devices" | "microphones") => Some(super::Sheet::Devices),
        Some("address") => Some(super::Sheet::Address),
        _ => None,
    };
    // The question stands at a call that rings here and waits to be taken.
    placed.held = (placed.sheet == Some(super::Sheet::Address))
        .then_some(super::state::Press::Take { film: false });
    placed.unfolded =
        (scene.sheet.as_deref() == Some("microphones")).then_some(super::state::Kind::Microphone);
}
