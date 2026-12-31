//! The interface's box shadows at a fraction of their cost, with the same
//! picture.
//!
//! Bevy draws every shadow as a rectangle of its own that reaches three blurs
//! beyond the box, and works out four slices of the blurred box for each pixel
//! of it, those under the panel too. A panel here has three shadows and the
//! lobby two dozen, which together paint the window 2.7 times over: on a Pixel
//! 6 Pro they were half of every frame (`docs/client/perf-client.md`).
//!
//! So all shadows of a box are drawn together, laid over one another as the
//! blending would have, and the formula is worked out at the corners of a grid
//! and not for every pixel: a shadow is soft, and between two lines a third of
//! a blur apart it is straight to less than a step of 255. Where nothing
//! changes the grid has no lines, so a panel is some thousand corners and a
//! pixel of its shadow one number to be blended (`shaders/box_shadow.wesl`).
//! A box nothing shines through has no shadow under it at all.
//!
//! Bevy still extracts, queues and sorts them; of each box's phase items the
//! first becomes ours ([`join`]) and the rest go. It also still draws what a
//! grid does not suit: a blur of a few pixels, a clip that is turned against
//! its box. With every new Bevy compare it with `bevy_ui_render`'s
//! `box_shadow` again: `tests::the_shadows_look_as_bevys` draws both.

use bevy::asset::{embedded_asset, load_embedded_asset};
use bevy::ecs::query::ROQueryItem;
use bevy::ecs::system::SystemParamItem;
use bevy::ecs::system::lifetimeless::{Read, SRes};
use bevy::math::Affine2;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy::render::render_phase::{
    AddRenderCommand, DrawFunctions, PhaseItem, RenderCommand, RenderCommandResult,
    SetItemPipeline, TrackedRenderPass, ViewSortedRenderPhases,
};
use bevy::render::render_resource::binding_types::uniform_buffer;
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, BlendState,
    ColorTargetState, ColorWrites, DynamicUniformBuffer, FragmentState, PipelineCache,
    PrimitiveState, RenderPipelineDescriptor, ShaderStages, ShaderType, SpecializedRenderPipeline,
    SpecializedRenderPipelines, TextureFormat, VertexState,
};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::sync_world::{MainEntityHashMap, MainEntityHashSet};
use bevy::render::view::{ExtractedView, ViewUniform, ViewUniformOffset, ViewUniforms};
use bevy::render::{Extract, ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems};
use bevy::ui::{BackgroundGradient, Gradient, UiGlobalTransform};
use bevy::ui_render::box_shadow::{
    DrawBoxShadows, ExtractedBoxShadow, ExtractedBoxShadows, prepare_shadows, queue_shadows,
};
use bevy::ui_render::{TransparentUi, UiCameraView};
use std::ops::Range;

/// Draws every box shadow with our shader.
pub struct SoftShadowPlugin;

impl Plugin for SoftShadowPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/box_shadow.wesl");
        let Some(render) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render
            .add_render_command::<TransparentUi, DrawShadows>()
            .init_resource::<SpecializedRenderPipelines<ShadowPipeline>>()
            .init_resource::<Hidden>()
            .init_resource::<Drawn>()
            .add_systems(RenderStartup, make_the_pipeline)
            .add_systems(ExtractSchedule, extract_what_hides)
            .add_systems(
                Render,
                (
                    join.in_set(RenderSystems::Queue).after(queue_shadows),
                    prepare
                        .in_set(RenderSystems::PrepareBindGroups)
                        .after(prepare_shadows),
                ),
            );
    }
}

/// Bevy's own drawing again, for measuring the two against each other.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq)]
pub struct AsBevy(pub bool);

/// The most shadows drawn together; a box with more keeps Bevy's drawing.
const LAYERS: usize = 4;

/// A blur below this many pixels has no room for a grid.
const FINE: f32 = 3.0;

/// As much as this and nothing of what lies beneath shows in 255 steps.
const OPAQUE: f32 = 0.999;

/// Boxes that hide part of their own shadow: that part in the box's own
/// space, and where the box stands.
#[derive(Resource, Default)]
struct Hidden {
    parts: MainEntityHashMap<(Rect, Affine2)>,
    /// Draw as Bevy does.
    off: bool,
}

/// Where a box hides its own shadow, in the box's own space.
fn hidden_part(
    node: &ComputedNode,
    colour: Option<&BackgroundColor>,
    gradient: Option<&BackgroundGradient>,
) -> Option<Rect> {
    let opaque = |colour: Color| colour.alpha() >= OPAQUE;
    let hides = colour.is_some_and(|it| opaque(it.0))
        || gradient.is_some_and(|it| {
            it.0.iter().any(|gradient| match gradient {
                Gradient::Linear(it) => it.stops.iter().all(|stop| opaque(stop.color)),
                Gradient::Radial(it) => it.stops.iter().all(|stop| opaque(stop.color)),
                Gradient::Conic(it) => it.stops.iter().all(|stop| opaque(stop.color)),
            })
        });
    let round = node.border_radius;
    let round = [
        round.top_left,
        round.top_right,
        round.bottom_left,
        round.bottom_right,
    ]
    .map(Vec2::max_element)
    .into_iter()
    .fold(0.0, f32::max);
    // The largest box within the round corners, and a pixel for their edge.
    let half = node.size() / 2.0 - round * (1.0 - std::f32::consts::FRAC_1_SQRT_2) - 1.0;
    (hides && half.min_element() > 0.0).then(|| Rect::from_center_half_size(Vec2::ZERO, half))
}

#[allow(clippy::type_complexity)]
fn extract_what_hides(
    mut hidden: ResMut<Hidden>,
    as_bevy: Extract<Option<Res<AsBevy>>>,
    boxes: Extract<
        Query<
            (
                Entity,
                &ComputedNode,
                &UiGlobalTransform,
                Option<&BackgroundColor>,
                Option<&BackgroundGradient>,
            ),
            With<BoxShadow>,
        >,
    >,
) {
    hidden.off = as_bevy.as_deref().is_some_and(|it| it.0);
    hidden.parts.clear();
    for (entity, node, place, colour, gradient) in &boxes {
        if let Some(part) = hidden_part(node, colour, gradient) {
            hidden.parts.insert(entity.into(), (part, place.into()));
        }
    }
}

#[derive(Resource)]
struct ShadowPipeline {
    layout: BindGroupLayoutDescriptor,
    shader: Handle<Shader>,
}

fn make_the_pipeline(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(ShadowPipeline {
        layout: BindGroupLayoutDescriptor::new(
            "soft_shadow_layout",
            &BindGroupLayoutEntries::sequential(
                ShaderStages::VERTEX,
                (
                    uniform_buffer::<ViewUniform>(true),
                    uniform_buffer::<ShadowsUniform>(true),
                ),
            ),
        ),
        shader: load_embedded_asset!(assets.as_ref(), "shaders/box_shadow.wesl"),
    });
}

impl SpecializedRenderPipeline for ShadowPipeline {
    type Key = TextureFormat;

    fn specialize(&self, format: TextureFormat) -> RenderPipelineDescriptor {
        RenderPipelineDescriptor {
            label: Some("soft_shadow_pipeline".into()),
            layout: vec![self.layout.clone()],
            vertex: VertexState {
                shader: self.shader.clone(),
                ..default()
            },
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleStrip,
                ..default()
            },
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                targets: vec![Some(ColorTargetState {
                    format,
                    blend: Some(BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            ..default()
        }
    }
}

/// One shadow, as the shader reads it.
#[derive(Clone, Copy, Default, ShaderType)]
struct ShadowUniform {
    /// Linear, not multiplied by its alpha.
    color: Vec4,
    /// Across, then down: top left, top right, bottom right, bottom left.
    radius_x: Vec4,
    radius_y: Vec4,
    centre: Vec2,
    half_size: Vec2,
    blur: f32,
}

/// The most lines of a grid one way; a box that needs more keeps Bevy's
/// drawing.
const LINES: usize = 192;

/// The shadows of one box, the lowest first, and the grid to draw them on.
/// Its space is that of the lowest one's.
#[derive(Clone, Copy, ShaderType)]
struct ShadowsUniform {
    shadows: [ShadowUniform; LAYERS],
    /// That space's axes on the window.
    axes: Vec4,
    origin: Vec2,
    count: u32,
    /// Four to a vector, from left to right and from top to bottom.
    across: [Vec4; LINES / 4],
    down: [Vec4; LINES / 4],
}

/// A box's shadows ready to draw: what the shader is told, and the parts of
/// the grid by columns and rows, without the one the box hides.
struct Grid {
    told: ShadowsUniform,
    parts: SmallParts,
}

type SmallParts = [Option<(Range<u32>, Range<u32>)>; 4];

/// One edge's zone in which a shadow changes, and how far apart lines may
/// stand in it.
type Zone = (f32, f32, f32);

/// The zones of a shadow along one axis: three blurs out, three or four and
/// the round of the corners in.
fn zones(centre: f32, half: f32, round: f32, blur: f32, inwards: f32) -> [Zone; 2] {
    let (out, within) = (3.0 * blur, round + inwards * blur);
    [
        (centre - half - out, centre - half + within, blur / 3.0),
        (centre + half - within, centre + half + out, blur / 3.0),
    ]
}

/// Adds the lines from `from` to `to`, both included, as near one another as
/// the zones they pass ask for.
fn lines(all: &mut Vec<f32>, from: f32, to: f32, zones: &[Zone]) {
    let start = all.len();
    all.push(from);
    let mut at = from;
    while at < to {
        let step = zones
            .iter()
            .filter(|(start, end, _)| (*start..*end).contains(&at))
            .map(|(.., step)| *step)
            .fold(f32::INFINITY, f32::min);
        let next = zones
            .iter()
            .flat_map(|(start, end, _)| [*start, *end])
            .filter(|line| *line > at)
            .fold(to, f32::min);
        // Not a sliver before a line that has to be there.
        at = if at + step * 1.2 >= next {
            next
        } else {
            at + step
        };
        all.push(at);
        if all.len() - start > LINES {
            break;
        }
    }
}

/// Fills `all` with the lines of both sides of a hole and of what lies
/// between, and says which of them are the hole's two edges.
fn lines_about(
    all: &mut Vec<f32>,
    from: f32,
    to: f32,
    hole: Option<(f32, f32)>,
    zones: &[Zone],
) -> (u32, u32) {
    all.clear();
    let hole = hole.map(|(start, end)| (start.clamp(from, to), end.clamp(from, to)));
    let Some((start, end)) = hole.filter(|(start, end)| start < end) else {
        lines(all, from, to, zones);
        return (0, 0);
    };
    let mut edges = [0; 2];
    for (part, (a, b)) in [(from, start), (start, end), (end, to)]
        .into_iter()
        .enumerate()
    {
        if a < b {
            all.pop();
            lines(all, a, b, zones);
        }
        if let Some(edge) = edges.get_mut(part) {
            #[allow(clippy::cast_possible_truncation)]
            {
                *edge = all.len().saturating_sub(1) as u32;
            }
        }
    }
    (edges[0], edges[1])
}

/// What a grid is worked out in, kept from box to box and from frame to frame.
#[derive(Default)]
struct Scratch {
    across: Axis,
    down: Axis,
}

/// Its half for one axis.
#[derive(Default)]
struct Axis {
    zones: Vec<Zone>,
    lines: Vec<f32>,
}

/// The grid for a box's shadows, or `None` where Bevy has to draw them.
/// `hidden` is the part of the box that hides them, and where the box stands.
fn grid<'a>(
    shadows: impl ExactSizeIterator<Item = &'a ExtractedBoxShadow> + Clone,
    hidden: Option<&(Rect, Affine2)>,
    Scratch { across, down }: &mut Scratch,
) -> Option<Grid> {
    let first = shadows.clone().next()?;
    let count = shadows.len();
    if count > LAYERS || shadows.clone().any(|it| it.blur_radius < FINE) {
        return None;
    }
    let home = first.transform.inverse();
    let mut told = [ShadowUniform::default(); LAYERS];
    let mut whole = Rect::EMPTY;
    across.zones.clear();
    down.zones.clear();
    for (told, shadow) in told.iter_mut().zip(shadows) {
        let centre = home.transform_point2(shadow.transform.translation);
        let round = shadow.radius;
        let round = [
            round.top_left,
            round.top_right,
            round.bottom_right,
            round.bottom_left,
        ];
        let (blur, half) = (shadow.blur_radius, shadow.size / 2.0);
        *told = ShadowUniform {
            color: shadow.color.to_vec4(),
            radius_x: Vec4::from_array(round.map(|it| it.x)),
            radius_y: Vec4::from_array(round.map(|it| it.y)),
            centre,
            half_size: half,
            blur,
        };
        whole = whole.union(Rect::from_center_size(centre, shadow.bounds));
        let most = round.into_iter().fold(Vec2::ZERO, Vec2::max);
        across
            .zones
            .extend(zones(centre.x, half.x, most.x, blur, 4.0));
        down.zones
            .extend(zones(centre.y, half.y, most.y, blur, 3.0));
    }
    let seen = clipped(whole, first)?;
    if seen.is_empty() {
        return Some(Grid::nothing());
    }
    let hole = hidden.map(|(part, place)| {
        // The box and its shadows are turned alike.
        Rect::from_center_size((home * *place).translation, part.size())
    });
    let hole = hole.filter(|hole| !hole.intersect(seen).is_empty());
    let (left, right) = lines_about(
        &mut across.lines,
        seen.min.x,
        seen.max.x,
        hole.map(|it| (it.min.x, it.max.x)),
        &across.zones,
    );
    let (top, bottom) = lines_about(
        &mut down.lines,
        seen.min.y,
        seen.max.y,
        hole.map(|it| (it.min.y, it.max.y)),
        &down.zones,
    );
    let (across, down) = (&across.lines, &down.lines);
    if across.len().max(down.len()) > LINES {
        return None;
    }
    #[allow(clippy::cast_possible_truncation)] // At most `LINES`, `LAYERS`.
    let (columns, rows, count) = (across.len() as u32 - 1, down.len() as u32 - 1, count as u32);
    let parts = if hole.is_some() {
        [
            (0..columns, 0..top),
            (0..columns, bottom..rows),
            (0..left, top..bottom),
            (right..columns, top..bottom),
        ]
        .map(|(x, y)| (!x.is_empty() && !y.is_empty()).then_some((x, y)))
    } else {
        [Some((0..columns, 0..rows)), None, None, None]
    };
    let turned = first.transform.matrix2;
    Some(Grid {
        told: ShadowsUniform {
            shadows: told,
            axes: Vec4::from((turned.x_axis, turned.y_axis)),
            origin: first.transform.translation,
            count,
            across: by_four(across),
            down: by_four(down),
        },
        parts,
    })
}

impl Grid {
    /// All of it clipped away.
    fn nothing() -> Self {
        Self {
            told: ShadowsUniform {
                shadows: [ShadowUniform::default(); LAYERS],
                axes: Vec4::ZERO,
                origin: Vec2::ZERO,
                count: 0,
                across: [Vec4::ZERO; LINES / 4],
                down: [Vec4::ZERO; LINES / 4],
            },
            parts: [None, None, None, None],
        }
    }
}

fn by_four(lines: &[f32]) -> [Vec4; LINES / 4] {
    let mut all = [Vec4::ZERO; LINES / 4];
    for (at, line) in lines.iter().enumerate().take(LINES) {
        all[at / 4][at % 4] = *line;
    }
    all
}

/// What is seen of `whole`, in the shadow's own space; `None` where a clip is
/// turned against it.
fn clipped(whole: Rect, shadow: &ExtractedBoxShadow) -> Option<Rect> {
    let mut seen = whole;
    let Some(clip) = &shadow.clip else {
        return Some(seen);
    };
    let Some(rects) = clip.rects() else {
        return Some(Rect::EMPTY);
    };
    for clip in rects {
        let to_clip = clip.world_to_clip_local * shadow.transform;
        let axes = to_clip.matrix2;
        if axes.x_axis.y.abs() > 1e-4 || axes.y_axis.x.abs() > 1e-4 {
            return None;
        }
        let back = to_clip.inverse();
        // An edge that clips nothing stands at infinity.
        let within = clip
            .rect
            .intersect(Rect::from_center_half_size(Vec2::ZERO, Vec2::splat(1e6)));
        seen = seen.intersect(Rect::from_corners(
            back.transform_point2(within.min),
            back.transform_point2(within.max),
        ));
    }
    Some(seen)
}

/// The phase items of a box's shadows become one, ours.
#[allow(clippy::too_many_arguments)]
fn join(
    extracted: Res<ExtractedBoxShadows>,
    hidden: Res<Hidden>,
    pipeline: Res<ShadowPipeline>,
    mut pipelines: ResMut<SpecializedRenderPipelines<ShadowPipeline>>,
    cache: Res<PipelineCache>,
    draws: Res<DrawFunctions<TransparentUi>>,
    ui_views: Query<&UiCameraView>,
    views: Query<&ExtractedView>,
    mut phases: ResMut<ViewSortedRenderPhases<TransparentUi>>,
    mut drawn: ResMut<Drawn>,
) {
    let drawn = &mut *drawn;
    drawn.shadows.clear();
    drawn.grids.clear();
    if hidden.off {
        return;
    }
    let (bevys, ours) = {
        let draws = draws.read();
        (draws.id::<DrawBoxShadows>(), draws.id::<DrawShadows>())
    };
    drawn.joined.clear();
    for view in ui_views.iter().filter_map(|view| views.get(view.0).ok()) {
        let Some(phase) = phases.get_mut(&view.retained_view_entity) else {
            continue;
        };
        let pipeline = pipelines.specialize(&cache, &pipeline, view.target_format);
        phase.items.retain(|(_, entity), item| {
            if item.draw_function != bevys {
                return true;
            }
            let ready = drawn.grids.entry(*entity).or_insert_with(|| {
                let (_, shadows) = extracted.box_shadows.get(entity)?;
                let grid = grid(
                    shadows.values(),
                    hidden.parts.get(entity),
                    &mut drawn.scratch,
                )?;
                Some((drawn.shadows.push(&grid.told), grid.parts))
            });
            if ready.is_none() {
                return true;
            }
            item.draw_function = ours;
            item.pipeline = pipeline;
            drawn.joined.insert(*entity)
        });
    }
}

/// What [`DrawShadows`] draws.
#[derive(Resource, Default)]
struct Drawn {
    shadows: DynamicUniformBuffer<ShadowsUniform>,
    group: Option<BindGroup>,
    /// By the box: its place among the shadows and the parts of its grid.
    /// `None` where Bevy draws it.
    grids: MainEntityHashMap<Option<(u32, SmallParts)>>,
    /// The boxes one of whose phase items is ours already.
    joined: MainEntityHashSet,
    scratch: Scratch,
}

#[allow(clippy::too_many_arguments)] // What a system asks the world for.
fn prepare(
    pipeline: Res<ShadowPipeline>,
    cache: Res<PipelineCache>,
    draws: Res<DrawFunctions<TransparentUi>>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    views: Res<ViewUniforms>,
    mut phases: ResMut<ViewSortedRenderPhases<TransparentUi>>,
    mut drawn: ResMut<Drawn>,
) {
    drawn.group = None;
    if drawn.shadows.is_empty() {
        return;
    }
    let ours = draws.read().id::<DrawShadows>();
    for phase in phases.values_mut() {
        for index in 0..phase.items.len() {
            let item = &mut phase.items[index];
            if item.draw_function == ours {
                // Bevy left out one whose own rectangle is clipped away.
                #[allow(clippy::cast_possible_truncation)]
                let at = index as u32;
                item.batch_range = at..at + 1;
            }
        }
    }
    drawn.shadows.write_buffer(&device, &queue);
    if let (Some(view), Some(shadows)) = (views.uniforms.binding(), drawn.shadows.binding()) {
        drawn.group = Some(device.create_bind_group(
            "soft_shadow_bind_group",
            &cache.get_bind_group_layout(&pipeline.layout),
            &BindGroupEntries::sequential((view, shadows)),
        ));
    }
}

type DrawShadows = (SetItemPipeline, DrawTogether);

struct DrawTogether;

impl<P: PhaseItem> RenderCommand<P> for DrawTogether {
    type Param = SRes<Drawn>;
    type ViewQuery = Read<ViewUniformOffset>;
    type ItemQuery = ();

    fn render<'w>(
        item: &P,
        view: ROQueryItem<'w, '_, Self::ViewQuery>,
        _: Option<()>,
        drawn: SystemParamItem<'w, '_, Self::Param>,
        pass: &mut TrackedRenderPass<'w>,
    ) -> RenderCommandResult {
        let drawn = drawn.into_inner();
        let Some(Some((offset, parts))) = drawn.grids.get(&item.main_entity()) else {
            return RenderCommandResult::Skip;
        };
        let Some(group) = drawn.group.as_ref() else {
            return RenderCommandResult::Failure("the shadows' bind group is missing");
        };
        pass.set_bind_group(0, group, &[view.offset, *offset]);
        // A row of the grid is one strip, two corners to a line.
        for (columns, rows) in parts.iter().flatten() {
            pass.draw(columns.start * 2..columns.end * 2 + 2, rows.clone());
        }
        RenderCommandResult::Success
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::offscreen;

    const SIZE: UVec2 = UVec2::new(640, 400);

    struct Bevys;
    impl Plugin for Bevys {
        fn build(&self, _: &mut App) {}
    }

    /// Panels large and small, square and round, with a wide and a narrow
    /// blur, spread, moved, cut off and turned, with one shadow and with
    /// several, and of glass, opaque or nothing but their shadow.
    fn panels(more: impl Plugin) -> Vec<u8> {
        let mut app = offscreen::client(more);
        let target = offscreen::canvas(&mut app, SIZE);
        let world = app.world_mut();
        let camera = world.spawn((Camera2d, target, Msaa::Off)).id();
        let ink = Color::srgba(0.0, 0.0, 0.0, 0.68);
        let lit = Color::srgba(1.0, 0.6, 0.2, 0.9);
        let none = Color::NONE;
        let glass = Color::srgba(0.2, 0.3, 0.1, 0.9);
        let solid = glass.with_alpha(1.0);
        for (at, size, round, shadow, turn, ground) in [
            ((60, 40), (260, 200), 18.0, (0, 12, 0, 14, ink), 0.0, glass),
            ((370, 30), (90, 60), 30.0, (4, 4, 6, 9, lit), 0.0, none),
            ((500, 40), (40, 40), 0.0, (0, 0, 10, 30, lit), 0.0, none),
            ((380, 150), (200, 30), 15.0, (0, 6, 0, 3, ink), 0.0, solid),
            ((400, 230), (120, 90), 12.0, (0, 0, 0, 12, lit), 0.4, solid),
            (
                (-40, 300),
                (200, 160),
                24.0,
                (10, 0, -8, 20, lit),
                0.0,
                solid,
            ),
            ((220, 300), (100, 60), 80.0, (0, 0, 4, 1, ink), 0.0, none),
        ] {
            let (x, y, spread, blur, colour) = shadow;
            let mut shadows = BoxShadow::new(colour, px(x), px(y), px(spread), px(blur));
            if ground != none {
                shadows
                    .0
                    .extend(crate::shellkit::surfaces::elevation_panel().0);
            }
            world.spawn((
                bevy::ui::UiTargetCamera(camera),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(at.0),
                    top: px(at.1),
                    width: px(size.0),
                    height: px(size.1),
                    border_radius: BorderRadius::new(px(round), px(round), px(round / 2.0), px(0)),
                    ..default()
                },
                bevy::ui::UiTransform::from_rotation(Rot2::radians(turn)),
                BackgroundColor(ground),
                shadows,
            ));
        }
        offscreen::picture(&mut app)
    }

    #[test]
    fn a_grid_has_lines_only_where_a_shadow_changes() {
        // Two edges of a blur of 9, 200 apart.
        let zones = zones(0.0, 100.0, 0.0, 9.0, 3.0);
        let mut all = Vec::new();
        lines(&mut all, -127.0, 127.0, &zones);
        assert_eq!((all[0], all[all.len() - 1]), (-127.0, 127.0));
        assert!(all.windows(2).all(|two| two[0] < two[1]));
        let within = |two: &[f32]| two[0] < -73.0 || two[1] > 73.0;
        for two in all.windows(2) {
            assert!(
                two[1] - two[0] <= if within(two) { 3.7 } else { 146.1 },
                "{two:?}"
            );
        }
        assert!((30..45).contains(&all.len()), "{}", all.len());
        // The hole's edges are lines, whether they stand in a zone or not.
        for (start, end) in [(-50.0, 60.0), (-126.5, 90.1), (-300.0, 60.0)] {
            let (left, right) = lines_about(&mut all, -127.0, 127.0, Some((start, end)), &zones);
            assert!((all[left as usize] - f32::max(start, -127.0)).abs() < 1e-4);
            assert!((all[right as usize] - end).abs() < 1e-4);
            assert!(all.windows(2).all(|two| two[0] < two[1]), "{all:?}");
        }
        let edges = lines_about(&mut all, -127.0, 127.0, Some((130.0, 140.0)), &zones);
        let mut plain = Vec::new();
        lines(&mut plain, -127.0, 127.0, &zones);
        assert_eq!((all, edges), (plain, (0, 0)));
    }

    #[test]
    #[ignore = "needs a graphics card"]
    fn the_shadows_look_as_bevys() {
        let bevys = panels(Bevys);
        let ground = &bevys[bevys.len() - 4..];
        let painted = bevys
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[..] != *ground)
            .count();
        assert!(painted > 60_000, "shadows on {painted} pixels");
        let ours = panels(SoftShadowPlugin);
        let (most, mean) = offscreen::apart(&bevys, &ours);
        // A step of 255 is one as it is stored, or half of one in linear
        // light, which some chips blend in: in a dark tone that is five.
        let light = |value: u8| Color::srgb_u8(value, 0, 0).to_linear().red * 255.0;
        let steps = |a: u8, b: u8| f32::from(a.abs_diff(b)).min(2.0 * (light(a) - light(b)).abs());
        let pixels = bevys.as_chunks::<4>().0.iter().zip(ours.as_chunks::<4>().0);
        let off = pixels
            .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| steps(*a, *b) > 2.01))
            .count();
        println!("{most} at most, {mean} on average; {off} pixels over two steps");
        // Bevy rounds after each of four shadows laid over one another, ours
        // once: two steps. What is over that is mostly one row of pixels, where
        // Bevy's formula jumps from the corners above to the ones below.
        // 29.12.2026: 139 pixels on an Apple M1 Max, 357 on an NVIDIA `GeForce`
        // RTX 4070 Ti (Vulkan, driver 595.112.07).
        assert!(off < bevys.len() / 4 / 500, "{off}");
        assert!(most <= 10 && mean < 0.2, "{most}, {mean}");
    }
}
