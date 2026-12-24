//! The moving surfaces the front door is drawn on, and the buttons that
//! answer the pointer.
//!
//! Two things live here because they are the same argument twice: a screen
//! that never moves reads as a screen that has stopped working. The lobby's
//! backdrop drifts, and a button leans towards the pointer and gives way
//! under a press — both small, both continuous, both switched off entirely by
//! [`baylee_client_core::prefs::Preferences::reduce_motion`].
//!
//! The backdrop is a shader rather than a picture for the reason
//! `docs/legal.md` §2 gives about the table's felt: ornament is the easiest
//! thing to borrow by accident, and arithmetic borrows nothing. It is also
//! the cheaper of the two — one full-screen pass with no texture to load, no
//! bytes in the wasm bundle, and nothing to fail to fetch in a browser.

use bevy::picking::hover::PickingInteraction;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::ui::Pressed;

use bevy::asset::embedded_asset;

pub mod finale;

// How a control answers the pointer is the kit's (`baylee_client_kit::feel`),
// below the lobby and the table; every name keeps its old path here.
pub use baylee_client_kit::feel::*;
use baylee_client_kit::motion::ReduceMotion;

/// The parameters of one ambient surface.
#[derive(Clone, Copy, ShaderType, Debug)]
pub struct AmbienceParams {
    /// The ground colour.
    pub low: Vec4,
    /// What the bands are drawn in.
    pub high: Vec4,
    /// Motion and brightness of the bands. Zero stills the surface.
    pub energy: f32,
    /// Offsets the field, so two surfaces on screen at once do not repeat.
    pub seed: f32,
    /// Width over height of the node, so the field is not stretched.
    pub aspect: f32,
    /// Padding to the 16-byte boundary a uniform needs.
    pub pad: f32,
}

/// A drifting field, as a UI material.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct AmbienceMaterial {
    /// Everything the shader reads.
    #[uniform(0)]
    pub params: AmbienceParams,
}

impl UiMaterial for AmbienceMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/ambience.wesl".into()
    }
}

/// A node carrying an ambient surface, so its aspect can be kept honest and
/// its energy answered to the motion preference.
#[derive(Component, Clone, Copy)]
pub struct Ambient {
    /// The energy this surface has when motion is allowed.
    pub energy: f32,
}

impl Default for Ambient {
    fn default() -> Self {
        Self { energy: 1.0 }
    }
}

/// Deterministic FNV-1a pulse key derived from a [`crate::shellkit::focus::Stop`],
/// letting every keyboard-indexed button preserve its click flare across rebuilds
/// automatically.
#[must_use]
pub fn stop_pulse_key(stop: &crate::shellkit::focus::Stop) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut h = OFFSET;
    for byte in stop
        .table
        .as_bytes()
        .iter()
        .chain(std::iter::once(&0xff))
        .chain(stop.id.as_bytes())
    {
        h ^= u64::from(*byte);
        h = h.wrapping_mul(PRIME);
    }
    h ^= u64::from(stop.item) | 0x1_0000;
    h = h.wrapping_mul(PRIME);
    h
}

/// Registers the material, ships its shader inside the binary, and runs the
/// two animations.
///
/// Embedded rather than loaded from `assets/`, for the same reason
/// [`crate::cardmat::CardMaterialPlugin`] gives: `index.html` copies only the
/// font directory to `dist/`, so a shader on disk would work natively and
/// silently fail to load in a browser.
pub struct AmbiencePlugin;

impl Plugin for AmbiencePlugin {
    fn build(&self, app: &mut App) {
        // The button animation is arithmetic over components and runs
        // anywhere, including in the headless tests that build the lobby's
        // node tree without a renderer.
        app.init_resource::<ClickPulseMemory>()
            .init_resource::<Held>()
            .init_resource::<ReduceMotion>()
            .add_systems(First, (mirror_motion, mirror_pause))
            .add_systems(Update, (feel, click_pulse.in_set(PulseSystems)).chain())
            .add_systems(PostUpdate, breathe.after(bevy::ui::UiSystems::Layout));
        // The surface is not: embedding a shader needs an asset server, and a
        // UI material needs a render world. A test app has neither, and
        // adding them regardless is a panic in every lobby test rather than
        // an honest "there is nothing to draw on here".
        if !app.world().contains_resource::<AssetServer>() {
            return;
        }
        embedded_asset!(app, "shaders/ambience.wesl");
        // The shell kit's primary-button light (`shellkit::sheen`).
        embedded_asset!(app, "shaders/kit_sheen.wesl");
        // The front door's unified support/funding card shimmer & liquid progress bar.
        embedded_asset!(app, "shaders/donate_aura.wesl");
        embedded_asset!(app, "shaders/chat_glass.wesl");
        embedded_asset!(app, "shaders/ranked_aura.wesl");
        embedded_asset!(app, "shaders/finale.wesl");
        finale::install(app);
        app.add_plugins(UiMaterialPlugin::<AmbienceMaterial>::default());
    }
}

/// Keeps the kit's [`ReduceMotion`] equal to the player's setting, in `First`
/// so every control system in `Update` reads this frame's. Compared before it
/// is written: a write marks the resource changed.
pub fn mirror_motion(
    prefs: Option<Res<crate::prefs::Prefs>>,
    reduce: Option<ResMut<ReduceMotion>>,
) {
    let want = ReduceMotion(prefs.is_some_and(|p| p.all().reduce_motion));
    if let Some(mut reduce) = reduce {
        reduce.set_if_neq(want);
    }
}

/// Holds the kit's wheel ([`baylee_client_kit::scroll::ScrollPaused`]) while
/// the screen moves under the pointer: an arrival at a table, or the lobby's
/// entrance (told through [`crate::outside::Behind`]). Written only when
/// that changes.
pub fn mirror_pause(
    journey: Option<Res<crate::journey::Journey>>,
    behind: Option<Res<crate::outside::Behind>>,
    paused: Option<ResMut<baylee_client_kit::scroll::ScrollPaused>>,
) {
    let want = journey.is_some_and(|j| j.active()) || behind.is_some_and(|b| b.entrance);
    if let Some(mut paused) = paused {
        paused.set_if_neq(baylee_client_kit::scroll::ScrollPaused(want));
    }
}

/// Adds [`AmbiencePlugin`] unless another plugin already did.
///
/// The lobby and the duel are separate plugins and either may be the only one
/// present; bevy panics on a duplicate, so "whoever gets there first" has to
/// be said out loud — the same shape [`crate::prefs::install`] uses.
pub fn install(app: &mut App) {
    if !app.is_plugin_added::<AmbiencePlugin>() {
        app.add_plugins(AmbiencePlugin);
    }
}

/// Keeps every ambient surface's aspect and energy in step with its node.
///
/// The aspect has to be written from here because a UI node's size is not
/// known until layout has run, and a field stretched to a 21:9 window looks
/// like a field that was authored for a different screen.
fn breathe(
    nodes: Query<(&Ambient, &ComputedNode, &MaterialNode<AmbienceMaterial>)>,
    materials: Option<ResMut<Assets<AmbienceMaterial>>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    quality: Option<Res<crate::quality::InUse>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let still = crate::quality::ambient_still(
        prefs.is_some_and(|p| p.all().reduce_motion),
        quality.as_deref(),
    );
    for (ambient, computed, handle) in &nodes {
        let size = computed.size();
        let raw_aspect = if size.y > 0.0 { size.x / size.y } else { 1.0 };
        let aspect = if raw_aspect.is_finite() && raw_aspect > 0.0 {
            raw_aspect
        } else {
            1.0
        };
        let energy = if still { 0.0 } else { ambient.energy };
        // Read before written: a write marks the material changed and
        // uploads it again, and this ran every frame for numbers that
        // change only with the window and the setting.
        let unchanged = materials.get(&handle.0).is_none_or(|m| {
            m.params.aspect.to_bits() == aspect.to_bits()
                && m.params.energy.to_bits() == energy.to_bits()
        });
        if unchanged {
            continue;
        }
        if let Some(mut material) = materials.get_mut(&handle.0) {
            material.params.aspect = aspect;
            material.params.energy = energy;
        }
    }
}

/// Drives stationary [`ClickPulse`] flares without touching `UiTransform`.
#[allow(
    clippy::type_complexity,
    clippy::too_many_arguments,
    clippy::too_many_lines
)]
pub fn click_pulse(
    time: Res<Time>,
    reduce: Option<Res<ReduceMotion>>,
    clicks: Option<Res<Messages<bevy::picking::events::PointerClick>>>,
    activations: Option<Res<Messages<crate::shellkit::focus::Activated>>>,
    memory: Option<ResMut<ClickPulseMemory>>,
    mut next: Local<ClickPulseMemory>,
    mut click_cursor: Local<bevy::ecs::message::MessageCursor<bevy::picking::events::PointerClick>>,
    mut activation_cursor: Local<
        bevy::ecs::message::MessageCursor<crate::shellkit::focus::Activated>,
    >,
    mut clicked: Local<Vec<Entity>>,
    mut activated: Local<Vec<crate::shellkit::focus::Stop>>,
    mut controls: Query<(
        Entity,
        Ref<Feel>,
        &mut ClickPulse,
        Option<&PulseKey>,
        Option<&crate::shellkit::focus::Stop>,
        Option<&PickingInteraction>,
        Has<Pressed>,
        Has<bevy::ui::InteractionDisabled>,
        Option<&Pickable>,
        Option<&ChildOf>,
        &mut BackgroundColor,
        Option<(&FeelBorder, &mut BorderColor)>,
        Option<&mut BoxShadow>,
    )>,
    held: Query<(
        Option<&PickingInteraction>,
        Has<Pressed>,
        Has<bevy::ui::InteractionDisabled>,
        Option<&PulseKey>,
        Option<&crate::shellkit::focus::Stop>,
    )>,
) {
    let still = ReduceMotion::on(reduce.as_deref());
    clicked.clear();
    activated.clear();
    if let Some(clicks) = clicks.as_deref() {
        for ev in click_cursor.read(clicks) {
            if ev.button == PointerButton::Primary {
                clicked.push(ev.entity);
            }
        }
    }
    if let Some(events) = activations.as_deref() {
        for ev in activation_cursor.read(events).filter(|ev| ev.by_key) {
            activated.push(ev.stop);
        }
    }
    let decay = (-11.0 * baylee_client_kit::motion::sanitize_dt(time.delta_secs())).exp();
    if let Some(mem) = memory.as_deref() {
        next.advance_from(mem, decay, still);
    }
    let idle = clicked.is_empty() && activated.is_empty() && (memory.is_none() || next.is_idle());
    for (
        entity,
        feel,
        mut pulse,
        own_key,
        own_stop,
        own,
        own_pressed,
        own_disabled,
        pickable,
        parent,
        mut colour,
        border_opt,
        shadow_opt,
    ) in &mut controls
    {
        let ignored = pickable.is_some_and(|p| !p.is_hoverable && !p.should_block_lower);
        let hit_target = if ignored {
            parent.map_or(entity, ChildOf::parent)
        } else {
            entity
        };
        let (interaction, native_pressed, parent_disabled, parent_key, parent_stop) = if ignored {
            held.get(hit_target).unwrap_or_default()
        } else {
            (own, own_pressed, false, None, None)
        };
        let disabled = own_disabled || parent_disabled;
        let pressed = !disabled
            && (native_pressed || matches!(interaction, Some(PickingInteraction::Pressed)));
        let previous = pulse.energy;
        // Don't hash every stop on a busy page just to look in an empty cache.
        if idle && !pressed && !pulse.was_pressed && previous == 0. {
            continue;
        }
        let stop = own_stop.or(parent_stop);
        let key = own_key
            .or(parent_key)
            .map(|k| k.0)
            .or_else(|| stop.map(stop_pulse_key));
        let remembered = key.filter(|_| memory.is_some()).map_or(0., |k| next.get(k));
        let click = clicked.contains(&entity)
            || clicked.contains(&hit_target)
            || stop.is_some_and(|s| activated.contains(s));
        // A press lights up immediately, then settles to a softer held state.
        // A confirmed click relights it. Cancellation only lets the light fade.
        let energy = if disabled || still {
            0.
        } else if (pressed && !pulse.was_pressed) || click {
            1.
        } else {
            let fade = (previous * decay).max(remembered);
            if pressed {
                fade.max(0.54)
            } else if fade < 0.004 {
                0.
            } else {
                fade
            }
        };
        if let Some(key) = key
            && (energy > remembered || (disabled && remembered > 0.))
            && memory.is_some()
        {
            next.record(key, energy);
        }
        if pulse.was_pressed != pressed || previous.to_bits() != energy.to_bits() {
            pulse.was_pressed = pressed;
            pulse.energy = energy;
        } else if !feel.is_changed() {
            continue;
        }
        if previous == 0. && energy == 0. {
            continue;
        }

        colour.set_if_neq(BackgroundColor(blend(
            feel.ground(),
            pulse.flash_bg,
            energy,
        )));
        if let Some((fb, mut border)) = border_opt {
            border.set_if_neq(BorderColor::all(blend(
                fb.tone(feel.warmth),
                pulse.flash_border,
                energy,
            )));
        }
        if let Some(mut shadow) = shadow_opt {
            let halo = (energy > 0.).then(|| ShadowStyle {
                color: pulse.halo.with_alpha(pulse.halo.alpha() * energy),
                x_offset: crate::shellkit::metrics::px_fixed(0.),
                y_offset: crate::shellkit::metrics::px_fixed(0.),
                spread_radius: crate::shellkit::metrics::px_fixed(1.5 * energy),
                blur_radius: crate::shellkit::metrics::px_fixed(10. + 4. * energy),
            });
            baylee_client_kit::elevation::set_control_shadow(
                &mut shadow,
                feel.warmth,
                pulse.keep_elevation,
                halo,
            );
        }
    }
    if let Some(mut memory) = memory
        && *memory != *next
    {
        std::mem::swap(&mut *memory, &mut *next);
    }
}

/// Spawns a full-bleed ambient surface, returning it for the caller to place.
///
/// Positioned absolutely and marked [`Pickable::IGNORE`]: it is the ground,
/// and a backdrop that swallowed clicks would make every button on top of it
/// unreachable.
///
/// Where it sits in the stack is the caller's business, and deliberately not
/// decided here. A surface spawned at the root needs a negative
/// [`GlobalZIndex`] to sit under the screen; the same call *inside* an overlay
/// must not have one, or it sinks below the screen it was meant to cover —
/// which is exactly what the loading veil did on its first attempt.
pub fn backdrop(
    commands: &mut Commands,
    materials: &mut Assets<AmbienceMaterial>,
    low: Color,
    high: Color,
    energy: f32,
    seed: f32,
) -> Entity {
    let handle = materials.add(AmbienceMaterial {
        params: AmbienceParams {
            low: LinearRgba::from(low).to_f32_array().into(),
            high: LinearRgba::from(high).to_f32_array().into(),
            energy,
            seed,
            aspect: 1.0,
            pad: 0.0,
        },
    });
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            MaterialNode(handle),
            Ambient { energy },
            Pickable::IGNORE,
        ))
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lightening must not move the hue. The accent is a saturated green with
    /// a channel near 1.0, which is exactly where a multiplicative highlight
    /// goes wrong.
    #[test]
    fn a_highlight_keeps_the_colour_it_highlights() {
        let accent = Color::srgb(0.30, 0.78, 0.70);
        let lit = shade(accent, 0.2).to_srgba();
        let base = accent.to_srgba();
        assert!(lit.red > base.red && lit.green > base.green && lit.blue > base.blue);
        // Every channel moves a fifth of the way to white, so the ordering of
        // the channels — which is what hue is — cannot change.
        assert!(lit.green > lit.blue && lit.blue > lit.red);
        let sunk = shade(accent, -0.2).to_srgba();
        assert!(sunk.green < base.green && sunk.green > lit.red * 0.0);
    }

    /// Zero is the resting state and has to leave the colour untouched: the
    /// system writes it every frame to every button on screen.
    #[test]
    fn an_unhovered_button_is_the_colour_it_was_built_with() {
        let tone = Color::srgb(0.11, 0.13, 0.16);
        let rest = shade(tone, 0.0).to_srgba();
        let base = tone.to_srgba();
        assert!((rest.red - base.red).abs() < 1e-6);
        assert!((rest.green - base.green).abs() < 1e-6);
        assert!((rest.blue - base.blue).abs() < 1e-6);
    }

    /// The WGSL is parsed and validated with the same front end wgpu uses.
    /// The alternative is finding a typo when a pipeline is built — in a
    /// browser, where there is no filesystem to look at.
    #[test]
    fn the_ambience_shader_compiles() {
        let prelude = "\
struct UiVertexOutput {
    @location(0) uv: vec2<f32>,
    @location(1) border_widths: vec4<f32>,
    @location(2) border_radius_x: vec4<f32>,
    @location(3) border_radius_y: vec4<f32>,
    @location(4) @interpolate(flat) size: vec2<f32>,
    @builtin(position) position: vec4<f32>,
};
struct Globals { time: f32 };
";
        // `check_wgsl` strips `import` lines, so what is imported has to be
        // put back by hand — the shared grain in this case, which is the
        // whole point of it being shared.
        let prelude = format!("{prelude}{}", include_str!("shaders/noise.wesl"));
        crate::cardmat::tests::check_wgsl(include_str!("shaders/ambience.wesl"), &prelude);
        crate::cardmat::tests::check_wgsl(include_str!("shaders/finale.wesl"), &prelude);
    }

    #[test]
    fn feel_handles_extreme_dt_and_stays_quiet_at_rest() {
        use std::time::Duration;

        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, feel);
        let button = app
            .world_mut()
            .spawn((
                Feel::new(Color::srgb(0.11, 0.13, 0.16)),
                PickingInteraction::None,
                BackgroundColor(Color::BLACK),
                UiTransform::default(),
                FeelBorder {
                    rest: Color::srgb(0.20, 0.22, 0.26),
                    hot: Color::srgb(0.55, 0.48, 0.30),
                    press: Color::srgb(0.10, 0.11, 0.14),
                },
                BorderColor::all(Color::BLACK),
                FeelShadow,
                crate::shellkit::surfaces::elevation_control(),
            ))
            .id();

        // First frame paints the initial resting colours from `is_changed()`.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();

        // Second frame at rest: zero change-detection mutations across all components.
        let tick = app.world().read_change_tick();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();
        let now = app.world().read_change_tick();
        let w = app.world();
        let btn = w.entity(button);
        let any_changed = btn
            .get_ref::<Feel>()
            .unwrap()
            .last_changed()
            .is_newer_than(tick, now)
            || btn
                .get_ref::<BackgroundColor>()
                .unwrap()
                .last_changed()
                .is_newer_than(tick, now)
            || btn
                .get_ref::<UiTransform>()
                .unwrap()
                .last_changed()
                .is_newer_than(tick, now)
            || btn
                .get_ref::<BorderColor>()
                .unwrap()
                .last_changed()
                .is_newer_than(tick, now)
            || btn
                .get_ref::<BoxShadow>()
                .unwrap()
                .last_changed()
                .is_newer_than(tick, now);
        assert!(!any_changed, "a resting button must touch no component");

        // Hovering with dt == 0.0 must not spuriously mutate `Feel`.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::ZERO);
        *app.world_mut()
            .get_mut::<PickingInteraction>(button)
            .unwrap() = PickingInteraction::Hovered;
        let tick = app.world().read_change_tick();
        app.update();
        let now = app.world().read_change_tick();
        let changed_on_zero_dt = app
            .world()
            .entity(button)
            .get_ref::<Feel>()
            .unwrap()
            .last_changed()
            .is_newer_than(tick, now);
        assert!(!changed_on_zero_dt, "zero dt cannot advance warmth");

        // A multi-second un-minimise wake spike (dt = 5.0s) must clamp cleanly
        // without overshooting past 1.0 or producing non-finite values.
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(5));
        app.update();
        let warmth = app.world().get::<Feel>(button).unwrap().warmth;
        assert!(
            warmth.is_finite() && warmth > 0.0 && warmth <= 1.0,
            "clamped wake spike must stay in (0, 1], got {warmth}"
        );
        let scale = app.world().get::<UiTransform>(button).unwrap().scale;
        assert!(scale.is_finite());
    }

    #[test]
    fn concurrent_despawn_and_hud_commands_log_zero_ecs_errors() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::time::Duration;

        static ECS_ERRORS: AtomicUsize = AtomicUsize::new(0);
        fn count_ecs_error(
            _err: bevy::ecs::error::BevyError,
            _ctx: bevy::ecs::error::ErrorContext,
        ) {
            ECS_ERRORS.fetch_add(1, Ordering::SeqCst);
        }

        #[derive(Component)]
        struct DoomedRoot;
        #[derive(Component)]
        struct OrphanProbe;

        ECS_ERRORS.store(0, Ordering::SeqCst);
        let mut app = App::new();
        app.set_error_handler(count_ecs_error);
        app.init_resource::<Time>().add_systems(
            Update,
            (
                |mut commands: Commands, roots: Query<Entity, With<DoomedRoot>>| {
                    for root in &roots {
                        commands.entity(root).try_despawn();
                    }
                },
                feel,
                |mut commands: Commands,
                 roots: Query<Entity, With<DoomedRoot>>,
                 buttons: Query<Entity, With<Feel>>| {
                    for root in &roots {
                        let c1 = commands.spawn(OrphanProbe).id();
                        let c2 = commands.spawn(OrphanProbe).id();
                        let c3 = commands.spawn(OrphanProbe).id();
                        crate::hud::add_child_if_alive(&mut commands, root, c1);
                        crate::hud::add_children_if_alive(&mut commands, root, &[c2]);
                        crate::hud::despawn_children_if_alive(&mut commands, root);
                        crate::hud::replace_children_if_alive(&mut commands, root, &[c3]);
                        commands.entity(root).try_despawn();
                    }
                    for button in &buttons {
                        commands.entity(button).try_insert(Visibility::Hidden);
                        commands.entity(button).try_remove::<FeelBorder>();
                        commands.entity(button).try_despawn();
                    }
                },
            )
                .chain(),
        );

        let root = app.world_mut().spawn(DoomedRoot).id();
        let button = app
            .world_mut()
            .spawn((
                Feel::new(Color::srgb(0.2, 0.2, 0.2)),
                PickingInteraction::Hovered,
                BackgroundColor(Color::BLACK),
                UiTransform::default(),
            ))
            .id();
        app.world_mut().entity_mut(root).add_child(button);

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();

        assert_eq!(
            ECS_ERRORS.load(Ordering::SeqCst),
            0,
            "concurrent despawn + feel + HUD deferred commands must emit zero ECS errors"
        );
        assert!(
            app.world().get_entity(root).is_err() && app.world().get_entity(button).is_err(),
            "doomed hierarchy was cleanly despawned"
        );
        let leaked = app
            .world_mut()
            .query_filtered::<Entity, With<OrphanProbe>>()
            .iter(app.world())
            .count();
        assert_eq!(
            leaked, 0,
            "children queued onto a concurrently despawned parent must not leak as orphans"
        );
    }

    #[test]
    fn click_pulse_flashes_without_moving_size_or_position_and_settles_quietly() {
        use std::time::Duration;

        let mut app = App::new();
        app.init_resource::<Time>()
            .add_systems(Update, (feel, click_pulse.in_set(PulseSystems)).chain());
        let base = Color::srgb(0.14, 0.28, 0.44);
        let button = app
            .world_mut()
            .spawn((
                Feel {
                    lift: 0.0,
                    ..Feel::new(base)
                },
                ClickPulse::primary(&crate::shellkit::look::DUSK),
                PickingInteraction::None,
                BackgroundColor(base),
                UiTransform::default(),
                FeelBorder {
                    rest: Color::srgb(0.30, 0.50, 0.68),
                    hot: Color::srgb(0.45, 0.72, 0.90),
                    press: Color::srgb(0.76, 0.95, 1.0),
                },
                BorderColor::all(Color::srgb(0.30, 0.50, 0.68)),
                crate::shellkit::surfaces::elevation_control(),
            ))
            .id();

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();

        // Press: colour brightens toward `flash_bg` instead of darkening, while
        // `UiTransform` scale and translation remain strictly untouched.
        *app.world_mut()
            .get_mut::<PickingInteraction>(button)
            .unwrap() = PickingInteraction::Pressed;
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();
        let tf_pressed = *app.world().get::<UiTransform>(button).unwrap();
        assert_eq!(tf_pressed.scale, Vec2::ONE);
        assert_eq!(tf_pressed.translation, bevy::ui::Val2::ZERO);
        let lit = app
            .world()
            .get::<BackgroundColor>(button)
            .unwrap()
            .0
            .to_srgba();
        assert!(
            lit.blue > base.to_srgba().blue + 0.15,
            "pulse must brighten in place, got {lit:?}"
        );

        // Release and decay back to rest: zero ECS writes once settled.
        *app.world_mut()
            .get_mut::<PickingInteraction>(button)
            .unwrap() = PickingInteraction::None;
        for _ in 0..50 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(16));
            app.update();
        }
        assert_eq!(app.world().get::<ClickPulse>(button).unwrap().energy, 0.0);
        assert_eq!(
            app.world().get::<UiTransform>(button).unwrap().scale,
            Vec2::ONE
        );

        let tick = app.world().read_change_tick();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();
        let now = app.world().read_change_tick();
        let e = app.world().entity(button);
        assert!(
            !e.get_ref::<ClickPulse>()
                .unwrap()
                .last_changed()
                .is_newer_than(tick, now)
                && !e
                    .get_ref::<BackgroundColor>()
                    .unwrap()
                    .last_changed()
                    .is_newer_than(tick, now)
                && !e
                    .get_ref::<BoxShadow>()
                    .unwrap()
                    .last_changed()
                    .is_newer_than(tick, now),
            "settled ClickPulse must write zero components at rest"
        );
    }

    #[test]
    fn a_held_button_softens_and_stops_writing_its_pulse_and_shadow() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<ClickPulseMemory>()
            .add_systems(Update, (feel, click_pulse).chain());
        let button = app
            .world_mut()
            .spawn((
                Node::default(),
                BackgroundColor(Color::BLACK),
                BoxShadow::default(),
                Feel::new(Color::BLACK),
                ClickPulse::secondary(&crate::shellkit::look::TAVERN),
                PulseKey(44),
                PickingInteraction::Pressed,
            ))
            .id();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(16));
        app.update();
        let energy = |app: &App| app.world().get::<ClickPulse>(button).unwrap().energy;
        assert!(energy(&app) > 0.99);
        for _ in 0..20 {
            app.update();
        }
        assert!(energy(&app) > 0.4 && energy(&app) < 0.7);
        let tick = app.world().read_change_tick();
        app.update();
        let now = app.world().read_change_tick();
        let face = app.world().entity(button);
        assert!(
            !face
                .get_ref::<ClickPulse>()
                .unwrap()
                .last_changed()
                .is_newer_than(tick, now)
        );
        assert!(
            !face
                .get_ref::<BoxShadow>()
                .unwrap()
                .last_changed()
                .is_newer_than(tick, now)
        );
        assert!(
            !app.world()
                .get_resource_ref::<ClickPulseMemory>()
                .unwrap()
                .last_changed()
                .is_newer_than(tick, now)
        );
    }

    #[test]
    fn keyboard_flare_follows_a_rebuilt_stop_and_reduced_motion_clears_it() {
        use crate::shellkit::focus::{Activated, Stop};
        use std::time::Duration;

        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<ClickPulseMemory>()
            .add_message::<Activated>()
            .add_systems(Update, (feel, click_pulse).chain());
        let stop = Stop::new("front", "submit");
        let owner = app.world_mut().spawn((Node::default(), stop)).id();
        let base = Color::srgb(0.10, 0.25, 0.36);
        let face = app
            .world_mut()
            .spawn((
                Node::default(),
                ChildOf(owner),
                Pickable::IGNORE,
                BackgroundColor(base),
                Feel::tinting_to(base, Color::WHITE),
                ClickPulse::primary(&crate::shellkit::look::TAVERN),
            ))
            .id();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(16));
        app.update();
        let activation = Activated {
            stop,
            entity: Entity::PLACEHOLDER,
            by_key: true,
        };
        // The entity the walker activated has gone. Its stop survives.
        app.world_mut().write_message(activation);
        app.update();
        let energy = |app: &App| app.world().get::<ClickPulse>(face).unwrap().energy;
        assert!(energy(&app) > 0.99);
        app.update();
        assert!((0. ..1.).contains(&energy(&app)));
        app.world_mut().write_message(activation);
        app.update();
        assert!(energy(&app) > 0.99);
        app.insert_resource(ReduceMotion(true));
        app.update();
        assert!(energy(&app).abs() < f32::EPSILON);
        assert_eq!(app.world().get::<BackgroundColor>(face).unwrap().0, base);
        assert!(app.world().resource::<ClickPulseMemory>().is_idle());
        app.insert_resource(ReduceMotion(false));
        app.world_mut()
            .entity_mut(owner)
            .insert(bevy::ui::InteractionDisabled);
        app.world_mut().write_message(activation);
        app.update();
        assert!(energy(&app).abs() < f32::EPSILON);
    }

    #[test]
    fn feel_requires_picking_interaction_and_click_pulse_survives_rebuild_via_memory() {
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(16),
            ))
            .init_resource::<ClickPulseMemory>()
            .add_systems(Update, (feel, click_pulse.in_set(PulseSystems)).chain());

        let stop = crate::shellkit::focus::Stop::new("front", "submit");
        let base = Color::srgb(0.10, 0.25, 0.36);
        // Spawning Feel without explicitly adding PickingInteraction must auto-insert it.
        let btn = app
            .world_mut()
            .spawn((
                Node::default(),
                BackgroundColor(base),
                BorderColor::all(Color::WHITE),
                BoxShadow::default(),
                Feel::tinting_to(base, Color::srgb(0.20, 0.42, 0.56)),
                ClickPulse::primary(&crate::shellkit::look::TAVERN),
                stop,
            ))
            .id();
        assert!(
            app.world().get::<PickingInteraction>(btn).is_some(),
            "Feel must require PickingInteraction so Bevy picking drives hover/press"
        );

        // Press triggers ClickPulse and stores energy in ClickPulseMemory.
        *app.world_mut().get_mut::<PickingInteraction>(btn).unwrap() = PickingInteraction::Pressed;
        app.update();
        assert!(app.world().get::<ClickPulse>(btn).unwrap().energy >= 0.99);

        // Simulate a UI tree rebuild (despawn old button, spawn a fresh one with same Stop).
        app.world_mut().despawn(btn);
        let rebuilt = app
            .world_mut()
            .spawn((
                Node::default(),
                BackgroundColor(base),
                BorderColor::all(Color::WHITE),
                BoxShadow::default(),
                Feel::tinting_to(base, Color::srgb(0.20, 0.42, 0.56)),
                ClickPulse::primary(&crate::shellkit::look::TAVERN),
                stop,
            ))
            .id();
        app.update();
        let carried = app.world().get::<ClickPulse>(rebuilt).unwrap().energy;
        // The remembered pulse decays once at 11/s across the rebuild frame.
        let expected = (-11.0_f32 * 0.016).exp();
        assert!(
            (carried - expected).abs() < 0.000_01,
            "rebuilt control must inherit decaying ClickPulse energy, got {carried}"
        );
    }
}
