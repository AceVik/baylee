//! One handoff from the OS window to the rendered arrival screen. Neither
//! shader compilation nor GPU submission follows the app's update count.
use bevy::{
    core_pipeline::blit::BlitPipeline,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_phase::ViewSortedRenderPhases,
        render_resource::{CachedPipelineState, PipelineCache, PipelineDescriptor},
        renderer::RenderQueue,
        view::window::ExtractedWindow,
    },
    ui_render::{TransparentUi, UiMaterialBatch},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    time::Duration,
};

#[derive(Clone, Copy)]
#[repr(u8)]
enum Waiting {
    // Zero means the render world has not reported a stage yet.
    Drawable = 1,
    Material,
    Output,
    Submission,
}

impl Waiting {
    const COMPLETE: u8 = Self::Submission as u8 + 1;
}

#[cfg(target_os = "macos")]
mod mac;

/// Kept in the main world until the window system has applied the reveal.
/// The orchestra waits for its removal. The render world has its own copy
/// until it schedules the GPU callback, even with pipelined rendering.
#[derive(Resource, Clone, Default)]
pub(crate) struct FirstPaint(Arc<AtomicU8>);

impl FirstPaint {
    // A resize can invalidate a surface during startup. The visible checklist
    // records milestones reached once and must never undo a GPU callback.
    fn reached(&self, phase: Waiting) {
        if self.0.fetch_max(phase as u8, Ordering::Relaxed) < phase as u8 {
            let stage = match phase {
                Waiting::Drawable => "window surface",
                Waiting::Material => "arrival material",
                Waiting::Output => "screen blit",
                Waiting::Submission => "GPU completion",
            };
            info!("first paint waiting for {stage}");
        }
    }

    pub(super) fn complete(&self) {
        self.0.store(Waiting::COMPLETE, Ordering::Release);
    }

    fn ready(&self) -> bool {
        self.0.load(Ordering::Acquire) == Waiting::COMPLETE
    }

    #[cfg(all(feature = "dev-control", target_os = "macos"))]
    pub(crate) fn waiting_for_drawable(&self) -> bool {
        self.0.load(Ordering::Acquire) == Waiting::Drawable as u8
    }
}

#[cfg(target_os = "macos")]
fn labels(settings: Option<&crate::settings::ClientSettings>) -> mac::Labels {
    use baylee_client_core::i18n::{Lang, Phrase};
    let lang = settings.map_or(Lang::En, |s| Lang::of(&s.lang));
    let ctrl = if lang == Lang::De { "Strg" } else { "Ctrl" };
    mac::Labels {
        phases: [
            Phrase::ArrivalWorld,
            Phrase::ArrivalGraphics,
            Phrase::ArrivalGraphics,
            Phrase::ArrivalLogin,
        ]
        .map(|phrase| phrase.text(lang).to_owned()),
        hint: format!(
            "{ctrl} + Shift + H     ·     {}",
            Phrase::RowBackdrop.text(lang)
        ),
    }
}

pub(super) fn install(app: &mut App) {
    let paint = FirstPaint::default();
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.insert_resource(paint.clone()).add_systems(
            Render,
            submitted
                .after(RenderSystems::Render)
                .before(RenderSystems::Cleanup)
                .run_if(resource_exists::<FirstPaint>),
        );
        #[cfg(target_os = "macos")]
        app.init_non_send::<mac::Splash>();
    }
    app.insert_resource(paint)
        .add_systems(PreUpdate, reveal.run_if(resource_exists::<FirstPaint>));
}

/// The arrival screen draws over a dark plate. Wait for its actual material
/// batch and the final blit to the swap chain. Background scenes may still be
/// compiling their own shaders or loading images at this point.
#[allow(clippy::too_many_arguments)] // The submitted view, its phase, pipelines and queue.
fn submitted(
    mut commands: Commands,
    paint: Res<FirstPaint>,
    windows: Query<&ExtractedWindow>,
    phases: Res<ViewSortedRenderPhases<TransparentUi>>,
    batches: Query<&UiMaterialBatch<crate::arrival::PassageMaterial>>,
    pipelines: Res<PipelineCache>,
    output: Res<BlitPipeline>,
    queue: Res<RenderQueue>,
) {
    if paint.ready() {
        commands.remove_resource::<FirstPaint>();
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    // Present consumes the texture. Its view lasts until the next extraction.
    if window.swap_chain_texture_view.is_none() || window.swap_chain_texture.is_some() {
        paint.reached(Waiting::Drawable);
        return;
    }
    let Some(format) = window.swap_chain_texture_view_format else {
        return;
    };
    let covered = phases.0.values().any(|phase| {
        phase.items.values().any(|item| {
            !item.batch_range.is_empty()
                && batches
                    .get(item.entity.0)
                    .is_ok_and(|batch| !batch.range.is_empty())
                && pipelines.get_render_pipeline(item.pipeline).is_some()
        })
    });
    if !covered {
        paint.reached(Waiting::Material);
        return;
    }
    if !pipelines.pipelines().any(|pipeline| {
        matches!(pipeline.state, CachedPipelineState::Ok(_))
            && matches!(&pipeline.descriptor, PipelineDescriptor::RenderPipelineDescriptor(desc)
            if desc.fragment.as_ref().is_some_and(|fragment| {
                fragment.shader == output.fragment_shader
                    && fragment.targets.iter().flatten().any(|target| target.format == format)
            }))
    }) {
        paint.reached(Waiting::Output);
        return;
    }
    info!("first arrival frame submitted");
    paint.reached(Waiting::Submission);
    let signal = paint.clone();
    queue.on_submitted_work_done(move || {
        info!("first arrival frame completed on GPU");
        signal.complete();
    });
    commands.remove_resource::<FirstPaint>();
}

// Some drivers only return a drawable once the window is mapped. Showing
// the window must not claim that a GPU frame is complete. A second watchdog
// starts *after* winit applied visibility. On a busy machine, the first two
// updates alone can cost several seconds before Metal can obtain a drawable.
const MAP_DEADLINE: Duration = Duration::from_secs(3);
const PAINT_DEADLINE: Duration = Duration::from_secs(8);

#[allow(clippy::too_many_arguments)] // The primary window, both clocks and optional AppKit cover.
fn reveal(
    mut commands: Commands,
    paint: Res<FirstPaint>,
    time: Res<Time<Real>>,
    frames: Res<bevy::diagnostic::FrameCount>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
    mut mapped: Local<Option<Duration>>,
    #[cfg(target_os = "macos")] mut splash: Option<NonSendMut<mac::Splash>>,
    #[cfg(target_os = "macos")] prefs: Option<Res<crate::prefs::Prefs>>,
    #[cfg(target_os = "macos")] settings: Option<Res<crate::settings::ClientSettings>>,
) {
    // Startup chooses the monitor. Let winit apply that request in Last
    // before ever making the window visible.
    if frames.0 == 0 {
        return;
    }
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    #[cfg(target_os = "macos")]
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    if !window.visible {
        if !paint.ready() {
            // Metal skips drawable acquisition for an invisible NSWindow.
            // Give that same window a native cover while the GPU warms up.
            #[cfg(target_os = "macos")]
            if let Some(splash) = splash.as_deref_mut() {
                if !splash.show(&window.title, labels(settings.as_deref()), still) {
                    warn!("Could not attach the native Baylee loading screen");
                }
            } else if time.elapsed() < MAP_DEADLINE {
                return;
            }
            #[cfg(not(target_os = "macos"))]
            if time.elapsed() < MAP_DEADLINE {
                return;
            }
        }
        window.visible = true;
        info!("window shown on frame {}", frames.0);
        // Winit applies visible in Last. Keep audio silent until then.
        return;
    }
    #[cfg(target_os = "macos")]
    if let Some(splash) = splash.as_deref_mut() {
        let stage = paint.0.load(Ordering::Acquire);
        splash.update(stage.saturating_sub(Waiting::Drawable as u8), still);
    }
    if !paint.ready() {
        let visible_for = time
            .elapsed()
            .saturating_sub(*mapped.get_or_insert(time.elapsed()));
        if visible_for < PAINT_DEADLINE {
            return;
        }
        warn!("No first arrival frame after {visible_for:?} visible, releasing startup cover");
        paint.complete();
    }
    #[cfg(target_os = "macos")]
    if let Some(splash) = splash.as_deref_mut()
        && !splash.dismiss(time.elapsed(), time.delta(), still)
    {
        return;
    }
    info!(
        "arrival visible on frame {} after {:?}",
        frames.0,
        time.elapsed()
    );
    commands.remove_resource::<FirstPaint>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_surface_change_cannot_rewind_startup_or_undo_completion() {
        let paint = FirstPaint::default();
        let renderer = paint.clone();
        assert!(!paint.ready());
        renderer.reached(Waiting::Drawable);
        assert_eq!(paint.0.load(Ordering::Acquire), 1);
        renderer.reached(Waiting::Output);
        renderer.reached(Waiting::Material);
        assert_eq!(paint.0.load(Ordering::Acquire), Waiting::Output as u8);
        renderer.reached(Waiting::Submission);
        assert!(!paint.ready());
        paint.complete();
        renderer.reached(Waiting::Drawable);
        assert!(paint.ready());
    }
}
