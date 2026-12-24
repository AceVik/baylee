//! The fireworks: two quads over the tavern, under every page and panel, for as
//! long as a show runs and no longer. The first is their light on the room, by
//! which what is drawn there is multiplied; the second are they themselves.

use super::tree::Pictures;
use super::{Holidays, TOP, calm};
use crate::lobby::home::{Heat, Home};
use crate::lobby::scenery::Scenery;
use crate::quality::{self, FilmOnly, InUse};
use baylee_client_core::lobby::home::{Area, View};
use baylee_client_core::season::place::Room;
use baylee_client_core::season::show::{Programme, SHELLS, Shell, Show, TINTS};
use baylee_client_kit::motion::ReduceMotion;
use bevy::asset::embedded_asset;
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor,
    ShaderType,
};
use bevy::shader::ShaderRef;
use bevy::window::PrimaryWindow;

/// How long before it leaves a shell is handed to the shader.
const AHEAD: f32 = 0.4;

/// How far the show may run from the wall's clock before it is set right, in
/// seconds: less than anybody sees, more than two clocks differ by.
const DRIFT: f32 = 0.25;

/// The size of a spark, in heights of the sky, and the least it has on a
/// screen, in its pixels.
const STAR: f32 = 0.0021;
const PIXELS: f32 = 1.15;

/// The steps the smoke comes and goes in, which nobody sees: between them
/// nothing is sent to the renderer.
const HAZE: f32 = 160.0;

/// One shell as the shader reads it (`sky.wesl`).
#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
struct Drawn {
    when: Vec4,
    path: Vec4,
    form: Vec4,
    first: Vec4,
    second: Vec4,
}

#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
pub(super) struct SkyParams {
    sky: Vec4,
    look: Vec4,
    show: Vec4,
    people: Vec4,
    tree: Vec4,
    shells: [Drawn; SHELLS],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(Part)]
pub(super) struct SkyMaterial {
    #[uniform(0)]
    params: SkyParams,
    #[texture(1)]
    #[sampler(2)]
    people: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    tree: Handle<Image>,
    part: Part,
}

/// Which of the two quads it is.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Part {
    /// The room, dark and lit by them.
    Room,
    /// The rockets, the bursts and their smoke.
    Sparks,
}

impl From<&SkyMaterial> for Part {
    fn from(material: &SkyMaterial) -> Self {
        material.part
    }
}

/// What lies there, times this colour and what this alpha leaves of it: from
/// dark to twice as bright, in the colour of a burst.
const LIGHTS: BlendState = BlendState {
    color: BlendComponent {
        src_factor: BlendFactor::Dst,
        dst_factor: BlendFactor::OneMinusSrcAlpha,
        operation: BlendOperation::Add,
    },
    alpha: BlendComponent {
        src_factor: BlendFactor::Zero,
        dst_factor: BlendFactor::One,
        operation: BlendOperation::Add,
    },
};

/// Who sits and stands in the painting (`art/baylee/lobby/figure-mask.svg`).
const PEOPLE: &str = "scenes/lobby/holiday/people.png";

impl UiMaterial for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/season/sky.wesl".into()
    }

    fn specialize(descriptor: &mut RenderPipelineDescriptor, key: UiMaterialKey<Self>) {
        let (entry, blend) = match key.bind_group_data {
            Part::Room => ("room", LIGHTS),
            Part::Sparks => ("sparks", BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        };
        if let Some(fragment) = &mut descriptor.fragment {
            fragment.entry_point = Some(entry.into());
            for target in fragment.targets.iter_mut().flatten() {
                target.blend = Some(blend);
            }
        }
    }
}

/// The node they are drawn in, and the show it holds.
#[derive(Component)]
pub(super) struct Sky {
    show: Show,
    programme: Programme,
    /// The renderer's clock at the show's second nought.
    start: f32,
    /// Up to which second its sounds were played.
    heard: f32,
    /// Its two quads.
    parts: [Handle<SkyMaterial>; 2],
}

/// How long a burst's sound is on its way, in seconds.
const LATE: f32 = 0.22;

/// The seconds after which a sound is not caught up on.
const MISSED: f32 = 0.5;

pub(super) fn install(app: &mut App) {
    embedded_asset!(app, "sky.wesl");
    app.add_plugins(UiMaterialPlugin::<SkyMaterial>::default());
    systems(app);
}

/// What needs no renderer.
pub(super) fn systems(app: &mut App) {
    app.add_systems(Update, (light_up, sound).chain());
}

fn drawn(shell: &Shell, wide: f32) -> Drawn {
    let tint = |i: usize| Vec3::from(TINTS[i]).extend(0.0);
    Drawn {
        when: Vec4::new(shell.rises, shell.bursts, shell.gone(), shell.seed),
        // Shares of the width become heights, as the shader measures.
        path: Vec4::new(
            shell.from.0 * wide,
            shell.from.1,
            shell.at.0 * wide,
            shell.at.1,
        ),
        form: Vec4::new(
            shell.size,
            f32::from(shell.shape as u8),
            f32::from(u8::from(shell.core)),
            shell.share,
        ),
        first: tint(shell.tints.0),
        second: tint(shell.tints.1),
    }
}

/// What the shader is told at this second of the show. `detail` is how much
/// work it may do (`Effects::detail`), and -1 where the device is struggling.
fn params(sky: &Sky, room: &Room, hung: bool, at: f32, pixel: f32, detail: f32) -> SkyParams {
    let (w, h) = room.window;
    let area = room.fireworks();
    let share = |at: Area| Vec4::new(at.x0 / w, at.y0 / h, at.width() / w, at.height() / h);
    let mut params = SkyParams {
        sky: Vec4::new(area.x0, area.y0, area.width(), area.height()) / h,
        look: Vec4::new(w / h, 1.0, STAR.max(PIXELS * pixel / area.height()), detail),
        show: Vec4::new(
            sky.start,
            sky.show.begins(),
            sky.show.ends(),
            (sky.programme.haze(at) * HAZE).round() / HAZE,
        ),
        // The close table's painting has another room behind it, out of focus.
        people: room
            .fit
            .filter(|_| room.view == View::Home)
            .map_or(Vec4::ZERO, |fit| share(fit.master)),
        tree: room.tree().filter(|_| hung).map_or(Vec4::ZERO, share),
        ..default()
    };
    // A narrow window has room for smaller bursts only.
    let wide = area.width() / area.height();
    let fits = (wide * 0.62).min(1.0);
    for (to, shell) in params
        .shells
        .iter_mut()
        .zip(sky.programme.around(at, AHEAD))
    {
        *to = drawn(shell, wide);
        to.form.x *= fits;
    }
    params
}

/// Lights the fireworks and puts them out.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn light_up(
    mut commands: Commands,
    time: Res<Time>,
    holidays: Option<Res<Holidays>>,
    (home, heat): (Option<Res<Home>>, Option<Res<Heat>>),
    (server, pictures): (Option<Res<AssetServer>>, Option<Res<Pictures>>),
    scenery: Option<Res<Scenery>>,
    reduce: Option<Res<ReduceMotion>>,
    (in_use, film): (Option<Res<InUse>>, Option<Res<FilmOnly>>),
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Option<Res<UiScale>>,
    materials: Option<ResMut<Assets<SkyMaterial>>>,
    mut skies: Query<(Entity, &mut Sky, &mut GlobalZIndex, &mut ZIndex)>,
) {
    let running = holidays.and_then(|holidays| Some((holidays.show()?, holidays.season.year)));
    let Some((((show, at), year), mut materials)) = running
        .filter(|_| !calm(reduce.as_deref(), in_use.as_deref()))
        .zip(materials)
    else {
        for (sky, ..) in &skies {
            commands.entity(sky).try_despawn();
        }
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let scale = scale.map_or(1.0, |scale| scale.0).max(1e-3);
    let fit = home.and_then(|home| home.fit);
    let room = Room {
        window: (window.width() / scale, window.height() / scale),
        fit,
        view: heat.as_ref().map_or(View::Home, |heat| heat.drawn()),
        top: fit.map_or(TOP, |fit| fit.beam),
    };
    if room.window.0 <= 0.0 || room.window.1 <= 0.0 {
        return;
    }
    let pixel = 1.0 / (window.scale_factor() * scale);
    let layer = super::layer(scenery.as_deref());
    // Behind what else lies there: the countdown's frame and the papers.
    let order = super::within(heat.as_deref(), -1);
    let outline = pictures.and_then(|pictures| pictures.outline(room.branches()));
    let hung = outline.is_some();
    let tree = outline.unwrap_or_default();
    let detail = if film.is_some_and(|film| film.on()) {
        -1.0
    } else {
        quality::ambient_detail(in_use.as_deref())
    };
    let now = time.elapsed_secs_wrapped();
    if let Some((_, mut sky, mut over, mut among)) =
        skies.iter_mut().find(|(_, sky, ..)| sky.show == show)
    {
        over.set_if_neq(layer);
        among.set_if_neq(order);
        let off = (now - at - sky.start + 1800.0).rem_euclid(3600.0) - 1800.0;
        if off.abs() > DRIFT {
            sky.start = now - at;
        }
        let params = params(&sky, &room, hung, at, pixel, detail);
        for handle in &sky.parts {
            if materials
                .get(handle)
                .is_some_and(|m| m.params != params || m.tree != tree)
                && let Some(mut material) = materials.get_mut(handle)
            {
                material.params = params;
                material.tree = tree.clone();
            }
        }
        return;
    }
    for (sky, ..) in &skies {
        commands.entity(sky).try_despawn();
    }
    // Everybody has the same ones at midnight, and every day has its own.
    let seed = match show {
        Show::Midnight => u64::from(year.unsigned_abs()),
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a day's seconds
        Show::Short => u64::from(year.unsigned_abs()) << 16 | (now as u64 & 0xffff),
    };
    let mut sky = Sky {
        show,
        programme: Programme::of(show, seed),
        start: now - at,
        heard: at,
        parts: default(),
    };
    let params = params(&sky, &room, hung, at, pixel, detail);
    let people = server.map_or_else(Handle::default, |server| server.load(PEOPLE));
    sky.parts = [Part::Room, Part::Sparks].map(|part| {
        materials.add(SkyMaterial {
            params,
            people: people.clone(),
            tree: tree.clone(),
            part,
        })
    });
    let quads = sky.parts.clone().map(MaterialNode);
    let holds = (
        sky,
        crate::lobby::shell::LobbyScreen,
        crate::lobby::home::again::full(),
        layer,
        order,
        Pickable::IGNORE,
    );
    commands.spawn(holds).with_children(|sky| {
        for quad in quads {
            sky.spawn((crate::lobby::home::again::full(), quad, Pickable::IGNORE));
        }
    });
}

/// Plays what has burst since the last frame.
fn sound(
    holidays: Option<Res<Holidays>>,
    mut skies: Query<&mut Sky>,
    mut effects: crate::sound::Effects,
) {
    let Some((show, at)) = holidays.and_then(|holidays| holidays.show()) else {
        return;
    };
    let Ok(mut sky) = skies.single_mut() else {
        return;
    };
    if sky.show != show {
        return;
    }
    let from = sky.heard.max(at - MISSED);
    sky.heard = at;
    let now = |second: f32| second > from && second <= at;
    let mut last = f32::MIN;
    for shell in sky.programme.around(at, 0.0) {
        // What bursts together is heard once.
        if shell.bursts <= last {
            continue;
        }
        last = shell.bursts;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 0 to 17
        let of = (shell.seed * 17.99) as u8;
        if now(shell.bursts + LATE) {
            effects.firework(of, (shell.size - 0.1) / 0.25, shell.at.0);
        }
        // One in three is heard on its way.
        if of.is_multiple_of(3) && now(shell.rises) {
            effects.rocket(shell.from.0);
        }
    }
}
