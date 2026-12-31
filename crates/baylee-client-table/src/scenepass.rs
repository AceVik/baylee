//! The table's scene in one render pass, at a resolution of its own.
//!
//! Bevy's `Core3d` draws a 3D view in two passes, the opaque things and then
//! the transparent ones, into targets of the window's size. With four samples
//! a pixel, the first writes colour and depth to memory, the second loads
//! both, writes both again, and each resolves the samples. A phone's graphics
//! chip draws tile by tile in memory of its own and is fast as long as
//! nothing leaves it: at 1440 × 3120 those six transfers are about 430 MB a
//! frame. On a Pixel 6 Pro one pass takes a sixth to a quarter less time, as
//! long as the table's shaders do not hide the difference, and it is what lets
//! the scene be smaller than the window, which saves far more
//! (`docs/client/perf-client.md` §"The phone").
//!
//! So the table's camera runs a schedule of its own, [`TableScene`]:
//!
//! 1. Where the graphics chip prepares the draw calls itself (most desktops,
//!    the newer phones), Bevy's four compute steps for that. Without them
//!    everything opaque is missing from the picture, and nothing says so.
//! 2. [`scene`]: opaque, cut-out and transparent things in one pass. Samples
//!    and depth are never stored, and are asked for as targets that need no
//!    memory where the driver can do that ([`TextureUsages::TRANSIENT_ATTACHMENT`]).
//! 3. FXAA, where it is asked for and the scene has the window's size.
//! 4. [`interface`]: the scene enlarged, if it was drawn smaller, and the
//!    interface over it at full size, in one pass.
//! 5. Bevy's own copy to the window.
//!
//! A phone's table is always drawn like this, and any other table whose scene is
//! smaller than its window, which Bevy cannot draw. A desktop's keeps Bevy's
//! schedule: it has nothing to win by ours.
//!
//! With every new Bevy, compare again: [`scene`] stands in for
//! `main_opaque_pass_3d` and `main_transparent_pass_3d` (without skybox,
//! order-independent transparency and transmission, which the table does not
//! use), [`interface`] for `ui_pass`, [`hide_the_samples`] works round
//! `prepare_view_targets` and `prepare_core_3d_depth_textures`, and
//! [`TableScene::schedule`] repeats what `GpuMeshPreprocessPlugin` puts before
//! `Core3d`'s main pass. The picture is compared with Bevy's by
//! `tests::one_pass_draws_the_picture_of_two`, on every kind of chip at hand.
//!
//! What a scene's shader has to know: its pixels are those of
//! `view.main_pass_viewport`, not of `view.viewport`, and it cannot read the
//! scene's colour or depth back. Nothing in the main world sees any of this:
//! pointing, picking and layout go by the window's size as before.

use bevy::anti_alias::fxaa::fxaa;
use bevy::asset::{embedded_asset, load_embedded_asset};
use bevy::camera::{ClearColorConfig, MainPassResolutionOverride};
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::core_3d::{
    AlphaMask3d, CORE_3D_DEPTH_FORMAT, Opaque3d, Transparent3d, prepare_core_3d_depth_textures,
};
use bevy::core_pipeline::schedule::Core3d;
use bevy::core_pipeline::upscaling::upscaling;
use bevy::ecs::entity::EntityHashMap;
use bevy::ecs::schedule::common_conditions::any_match_filter;
use bevy::ecs::schedule::{ScheduleBuildSettings, ScheduleLabel};
use bevy::pbr::{
    PreprocessBindGroups, PreprocessPipelines, SkipGpuPreprocess, allocate_uniforms,
    early_gpu_preprocess, main_build_indirect_parameters, unpack_bins,
};
use bevy::prelude::*;
use bevy::render::camera::{CameraRenderGraph, ExtractedCamera};
use bevy::render::diagnostic::RecordDiagnostics;
use bevy::render::extract_component::{ExtractComponent, ExtractComponentPlugin};
use bevy::render::render_phase::{ViewBinnedRenderPhases, ViewSortedRenderPhases};
use bevy::render::render_resource::binding_types::{sampler, texture_2d};
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries,
    CachedRenderPipelineId, ColorTargetState, ColorWrites, Extent3d, FilterMode, FragmentState,
    LoadOp, Operations, PipelineCache, RenderPassColorAttachment, RenderPassDepthStencilAttachment,
    RenderPassDescriptor, RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor,
    ShaderStages, SpecializedRenderPipeline, SpecializedRenderPipelines, StoreOp,
    TextureDescriptor, TextureDimension, TextureFormat, TextureSampleType, TextureUsages,
    TextureViewId,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::texture::{CachedTexture, TextureCache};
use bevy::render::view::{
    ExtractedView, Msaa, NoIndirectDrawing, ViewTarget, prepare_view_targets,
};
use bevy::render::{Render, RenderApp, RenderStartup, RenderSystems};
use bevy::ui_render::{TransparentUi, UiCameraView, UiViewTarget};

/// What the table's camera runs in place of Bevy's `Core3d`.
#[derive(ScheduleLabel, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TableScene;

impl TableScene {
    fn schedule() -> Schedule {
        let mut schedule = Schedule::new(Self);
        // As `Core3d::base_schedule`: nothing in here sends commands.
        schedule.set_build_settings(ScheduleBuildSettings {
            auto_insert_apply_deferred: false,
            ..default()
        });
        // No prepass, shadow or occlusion culling: the table has none of them,
        // so what `Core3d` does early, late and for the main pass is one chain.
        let draw_calls = (
            allocate_uniforms,
            unpack_bins,
            early_gpu_preprocess,
            main_build_indirect_parameters.run_if(
                any_match_filter::<(
                    With<PreprocessBindGroups>,
                    Without<SkipGpuPreprocess>,
                    Without<NoIndirectDrawing>,
                )>,
            ),
        )
            .chain()
            .run_if(resource_exists::<PreprocessPipelines>);
        schedule.add_systems(
            (
                draw_calls,
                scene,
                fxaa.run_if(not(drawn_smaller)),
                interface,
                upscaling,
            )
                .chain(),
        );
        schedule
    }
}

/// How the table's scene is drawn.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct ScenePass {
    /// In one pass of our own, or as Bevy draws a 3D view. `None`: whichever
    /// suits the device ([`ScenePass::ours`]).
    pub own: Option<bool>,
    /// The scene's size as a part of the window's, above 0 and at most 1.
    pub scale: f32,
}

impl Default for ScenePass {
    fn default() -> Self {
        Self {
            own: None,
            scale: 1.0,
        }
    }
}

impl ScenePass {
    /// Ours on a phone, whose chip gains by it at every size, and where the
    /// scene is smaller than the window.
    fn ours(self, phone: bool) -> bool {
        self.own.unwrap_or(phone || self.scale < 1.0)
    }
}

/// On a camera whose scene is drawn by [`TableScene`]: the scene's size as a
/// part of the window's.
#[derive(Component, ExtractComponent, Clone, Copy, Debug, PartialEq)]
#[extract_app(RenderApp)]
pub struct SceneScale(f32);

/// The scene's size in pixels for a window of `window` pixels.
fn scene_size(window: UVec2, scale: f32) -> UVec2 {
    if scale >= 1.0 {
        return window;
    }
    (window.as_vec2() * scale)
        .round()
        .as_uvec2()
        .clamp(UVec2::ONE, window)
}

/// Gives the table's camera its schedule, or Bevy's back.
#[allow(clippy::type_complexity)]
fn choose_the_pass(
    mut commands: Commands,
    pass: Res<ScenePass>,
    mut cameras: Query<
        (
            Entity,
            &mut CameraRenderGraph,
            Option<&SceneScale>,
            &mut Camera3d,
        ),
        With<crate::table::TableCamera>,
    >,
) {
    let ours = pass.ours(crate::quality::MOBILE);
    for (entity, mut graph, scale, mut camera) in &mut cameras {
        if !pass.is_changed() && !camera.is_added() {
            continue;
        }
        // Bevy's own depth is written by nobody then, and takes no memory
        // where a chip keeps such a target to itself.
        let mut depth = TextureUsages::RENDER_ATTACHMENT;
        depth.set(TextureUsages::TRANSIENT_ATTACHMENT, ours);
        camera.depth_texture_usages = depth.into();
        if ours {
            graph.set(TableScene);
            let want = SceneScale(pass.scale.clamp(0.1, 1.0));
            if scale != Some(&want) {
                commands.entity(entity).try_insert(want);
            }
        } else {
            graph.set(Core3d);
            commands.entity(entity).try_remove::<SceneScale>();
        }
    }
}

/// The targets a scene is drawn into.
#[derive(Component)]
struct SceneTargets {
    /// The samples of the pixels, where there is more than one.
    samples: Option<CachedTexture>,
    depth: CachedTexture,
    /// The finished scene, where it is smaller than the window; else that is
    /// the view's main texture.
    small: Option<(CachedTexture, CachedRenderPipelineId)>,
}

/// The view's scene is smaller than its window.
fn drawn_smaller(view: ViewQuery<Option<&SceneTargets>>) -> bool {
    view.into_inner().is_some_and(|own| own.small.is_some())
}

/// A scene keeps the window's size until the pipeline that enlarges it is
/// there, or some frames would be without a table. A phone asks for it at the
/// full size already, before `Auto` takes its first step down.
fn wait_for_the_enlarger(
    pipelines: Res<PipelineCache>,
    mut kinds: ResMut<SpecializedRenderPipelines<Enlarger>>,
    enlarger: Res<Enlarger>,
    mut views: Query<(&ExtractedView, &mut SceneScale)>,
) {
    for (view, mut scale) in &mut views {
        let enlarger = kinds.specialize(&pipelines, &enlarger, view.target_format);
        if pipelines.get_render_pipeline(enlarger).is_none() {
            // The render world's own copy, new in every frame.
            scale.0 = 1.0;
        }
    }
}

/// What `view.main_pass_viewport` tells the scene's shaders.
fn tell_the_size(
    mut commands: Commands,
    views: Query<(Entity, &ExtractedCamera, Option<&SceneScale>), With<ExtractedView>>,
) {
    for (entity, camera, scale) in &views {
        match (scale, camera.physical_viewport_size) {
            (Some(SceneScale(scale)), Some(window)) if *scale < 1.0 => {
                let size = scene_size(window, *scale);
                commands
                    .entity(entity)
                    .insert(MainPassResolutionOverride(size));
            }
            _ => {
                commands
                    .entity(entity)
                    .try_remove::<MainPassResolutionOverride>();
            }
        }
    }
}

/// Each view's samples while Bevy makes targets that [`TableScene`] does not
/// use.
#[derive(Resource, Default)]
struct Samples(EntityHashMap<Msaa>);

/// Bevy sizes its multisampled colour and depth by the view's `Msaa`. They
/// would be 2 × 72 MB on a phone, and nothing would draw into them.
fn hide_the_samples(
    mut hidden: ResMut<Samples>,
    mut views: Query<(Entity, &mut Msaa), With<SceneScale>>,
) {
    hidden.0.clear();
    for (entity, mut msaa) in &mut views {
        hidden.0.insert(entity, *msaa);
        *msaa = Msaa::Off;
    }
}

/// The pipelines and the view's bindings go by the real number again.
fn show_the_samples(mut hidden: ResMut<Samples>, mut views: Query<&mut Msaa>) {
    for (entity, samples) in hidden.0.drain() {
        if let Ok(mut msaa) = views.get_mut(entity) {
            *msaa = samples;
        }
    }
}

#[allow(clippy::type_complexity)]
fn prepare_targets(
    mut commands: Commands,
    device: Res<RenderDevice>,
    mut textures: ResMut<TextureCache>,
    pipelines: Res<PipelineCache>,
    mut kinds: ResMut<SpecializedRenderPipelines<Enlarger>>,
    enlarger: Res<Enlarger>,
    views: Query<(
        Entity,
        &ExtractedCamera,
        &ExtractedView,
        &Msaa,
        Option<&SceneScale>,
        Has<SceneTargets>,
    )>,
) {
    for (entity, camera, view, msaa, scale, had) in &views {
        let (Some(SceneScale(scale)), Some(window)) = (scale, camera.physical_viewport_size) else {
            if had {
                commands.entity(entity).try_remove::<SceneTargets>();
            }
            continue;
        };
        let size = scene_size(window, *scale);
        let mut target = |label, samples, format, usage| {
            textures.get(
                &device,
                TextureDescriptor {
                    label: Some(label),
                    size: Extent3d {
                        width: size.x,
                        height: size.y,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: TextureDimension::D2,
                    format,
                    usage: TextureUsages::RENDER_ATTACHMENT | usage,
                    view_formats: &[],
                },
            )
        };
        let passing = TextureUsages::TRANSIENT_ATTACHMENT;
        let format = view.target_format;
        let targets = SceneTargets {
            samples: (msaa.samples() > 1)
                .then(|| target("table_samples", msaa.samples(), format, passing)),
            depth: target("table_depth", msaa.samples(), CORE_3D_DEPTH_FORMAT, passing),
            small: (size != window).then(|| {
                (
                    target("table_scene", 1, format, TextureUsages::TEXTURE_BINDING),
                    kinds.specialize(&pipelines, &enlarger, format),
                )
            }),
        };
        commands.entity(entity).insert(targets);
    }
}

/// Everything on the table, in one pass.
fn scene(
    world: &World,
    view: ViewQuery<(&ExtractedCamera, &ExtractedView, &ViewTarget, &SceneTargets)>,
    opaque: Res<ViewBinnedRenderPhases<Opaque3d>>,
    cut_out: Res<ViewBinnedRenderPhases<AlphaMask3d>>,
    transparent: Res<ViewSortedRenderPhases<Transparent3d>>,
    background: Res<ClearColor>,
    mut ctx: RenderContext,
) {
    let entity = view.entity();
    let (camera, extracted, target, own) = view.into_inner();
    let id = &extracted.retained_view_entity;
    let (Some(opaque), Some(cut_out), Some(transparent)) =
        (opaque.get(id), cut_out.get(id), transparent.get(id))
    else {
        return;
    };
    let picture = if let Some((small, _)) = &own.small {
        &small.default_view
    } else {
        // Bevy clears a main texture at its first use in a frame, and this is
        // it; what draws into it next has to load it.
        let _ = target.get_unsampled_color_attachment();
        target.main_texture_view()
    };
    let colour = match camera.clear_color {
        ClearColorConfig::Custom(colour) => colour,
        ClearColorConfig::Default | ClearColorConfig::None => background.0,
    };
    let load = LoadOp::Clear(LinearRgba::from(colour).into());
    let colour = match &own.samples {
        Some(samples) => RenderPassColorAttachment {
            view: &samples.default_view,
            depth_slice: None,
            resolve_target: Some(picture),
            ops: Operations {
                load,
                store: StoreOp::Discard,
            },
        },
        None => RenderPassColorAttachment {
            view: picture,
            depth_slice: None,
            resolve_target: None,
            ops: Operations {
                load,
                store: StoreOp::Store,
            },
        },
    };

    let recorder = ctx.diagnostic_recorder();
    let recorder = recorder.as_deref();
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("table_scene"),
        color_attachments: &[Some(colour)],
        depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
            view: &own.depth.default_view,
            depth_ops: Some(Operations {
                // Reversed depth: nothing is further than 0.
                load: LoadOp::Clear(0.0),
                store: StoreOp::Discard,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    let span = recorder.pass_span(&mut pass, "table_scene");
    let drawn = [
        (!opaque.is_empty()).then(|| opaque.render(&mut pass, world, entity)),
        (!cut_out.is_empty()).then(|| cut_out.render(&mut pass, world, entity)),
        (!transparent.items.is_empty()).then(|| transparent.render(&mut pass, world, entity)),
    ];
    span.end(&mut pass);
    for fault in drawn.into_iter().flatten().filter_map(Result::err) {
        error!("the table's scene was not drawn whole: {fault:?}");
    }
}

/// The scene brought to the window's size, and the interface over it. One
/// pass: between two the window's whole picture would go to memory and back.
#[allow(clippy::too_many_arguments)]
fn interface(
    world: &World,
    view: ViewQuery<(&ViewTarget, &SceneTargets, Option<&UiCameraView>)>,
    ui_views: Query<&ExtractedView, With<UiViewTarget>>,
    phases: Res<ViewSortedRenderPhases<TransparentUi>>,
    pipelines: Res<PipelineCache>,
    enlarger: Res<Enlarger>,
    mut kept: Local<Option<(TextureViewId, BindGroup)>>,
    mut ctx: RenderContext,
) {
    let (target, own, ui) = view.into_inner();
    let ui = ui.and_then(|ui| {
        let phase = phases.get(&ui_views.get(ui.0).ok()?.retained_view_entity)?;
        (!phase.items.is_empty()).then_some((ui.0, phase))
    });
    if own.small.is_none() {
        // It would keep a texture alive that nobody draws into any more.
        *kept = None;
    }
    let small = own.small.as_ref().and_then(|(small, pipeline)| {
        let pipeline = pipelines.get_render_pipeline(*pipeline)?;
        let view = &small.default_view;
        if kept.as_ref().is_none_or(|(id, _)| *id != view.id()) {
            let group = ctx.render_device().create_bind_group(
                "table_enlarger",
                &pipelines.get_bind_group_layout(&enlarger.layout),
                &BindGroupEntries::sequential((view, &enlarger.between)),
            );
            *kept = Some((view.id(), group));
        }
        Some((pipeline, &kept.as_ref()?.1))
    });
    if ui.is_none() && small.is_none() {
        return;
    }

    let recorder = ctx.diagnostic_recorder();
    let recorder = recorder.as_deref();
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("table_interface"),
        color_attachments: &[Some(target.get_unsampled_color_attachment())],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    let span = recorder.pass_span(&mut pass, "table_interface");
    if let Some((pipeline, group)) = small {
        pass.set_render_pipeline(pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }
    let drawn = ui.map(|(entity, phase)| phase.render(&mut pass, world, entity));
    span.end(&mut pass);
    if let Some(Err(fault)) = drawn {
        error!("the interface was not drawn whole: {fault:?}");
    }
}

/// Draws a small scene at the window's size.
#[derive(Resource)]
struct Enlarger {
    layout: BindGroupLayoutDescriptor,
    between: Sampler,
    corners: FullscreenShader,
    shader: Handle<Shader>,
}

fn make_the_enlarger(
    mut commands: Commands,
    device: Res<RenderDevice>,
    corners: Res<FullscreenShader>,
    server: Res<AssetServer>,
) {
    commands.insert_resource(Enlarger {
        layout: BindGroupLayoutDescriptor::new(
            "table_enlarger",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::FRAGMENT,
                (
                    texture_2d(TextureSampleType::Float { filterable: true }),
                    sampler(SamplerBindingType::Filtering),
                ),
            ),
        ),
        between: device.create_sampler(&SamplerDescriptor {
            label: Some("table_enlarger"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
        corners: corners.clone(),
        shader: load_embedded_asset!(server.as_ref(), "shaders/enlarge.wesl"),
    });
}

impl SpecializedRenderPipeline for Enlarger {
    type Key = TextureFormat;

    fn specialize(&self, format: TextureFormat) -> RenderPipelineDescriptor {
        RenderPipelineDescriptor {
            label: Some("table_enlarger".into()),
            layout: vec![self.layout.clone()],
            vertex: self.corners.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                targets: vec![Some(ColorTargetState {
                    format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            ..default()
        }
    }
}

/// Installs the pass. The camera chooses it as [`ScenePass`] says.
pub struct ScenePassPlugin;

impl Plugin for ScenePassPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/enlarge.wesl");
        app.init_resource::<ScenePass>()
            .add_plugins(ExtractComponentPlugin::<SceneScale>::default())
            .add_systems(PostUpdate, choose_the_pass);
        let Some(render) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render
            .init_resource::<SpecializedRenderPipelines<Enlarger>>()
            .init_resource::<Samples>()
            .add_schedule(TableScene::schedule())
            .add_systems(RenderStartup, make_the_enlarger)
            .add_systems(
                Render,
                (
                    (wait_for_the_enlarger, tell_the_size)
                        .chain()
                        .in_set(RenderSystems::PrepareViews),
                    hide_the_samples
                        .in_set(RenderSystems::PrepareViews)
                        .before(prepare_view_targets),
                    show_the_samples
                        .in_set(RenderSystems::PrepareResources)
                        .after(prepare_core_3d_depth_textures),
                    prepare_targets
                        .in_set(RenderSystems::PrepareResources)
                        .after(show_the_samples),
                ),
            );
    }
}

#[cfg(test)]
mod tests;
