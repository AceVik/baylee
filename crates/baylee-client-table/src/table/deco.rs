//! Procedural 3D tabletop decorations for Ranked, Advent and Adventure.
//!
//! Everything here is strictly unlit (`unlit: true`) with analytically baked
//! vertex shading so it respects the table stage's zero-light contract
//! (`crate::unlit`), carries `Pickable::IGNORE` so card/pile hitboxes are
//! untouched, carries `DuelStage` so closing the table despawns everything in
//! one sweep, and sits strictly on or outside the padded rail — mathematically
//! clear of every playmat and card across 2P–8P.

#[allow(clippy::wildcard_imports)] // the table's shared vocabulary
use super::*;
use crate::feltmat::{ActiveTableTheme, TableTheme};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

mod adventure;

/// Marks every 3D decoration entity owned by this module.
#[derive(Component)]
pub struct TableDeco;

/// Tracks which theme and table span the currently spawned 3D props belong to.
#[derive(Resource, Default, Debug)]
pub struct TableDecoState {
    built: Option<(TableTheme, [i32; 2])>,
    roots: Vec<Entity>,
}

/// Animated 3D candle flame (gentle organic flicker & micro sway).
#[derive(Component, Clone, Copy, Debug)]
pub struct DecoFlame {
    phase: f32,
    base_pos: Vec3,
    base_scale: Vec3,
}

/// Animated additive soft halo / twinkling fairy light / crystal aura.
#[derive(Component, Clone, Copy, Debug)]
pub struct DecoGlow {
    phase: f32,
    speed: f32,
    min_alpha: f32,
    max_alpha: f32,
    rgb: [f32; 3],
    base_scale: Vec3,
}

/// Subtle levitation & slow rotation for high-tier Ranked floating gems/rings.
#[derive(Component, Clone, Copy, Debug)]
pub struct DecoFloat {
    phase: f32,
    base_y: f32,
    bob_amp: f32,
    rot_speed: f32,
}

/// Cleans the state tracker when leaving a duel (`OnEnter(DuelPhase::Closed)`).
///
/// The entities themselves carry [`DuelStage`] and are torn down by
/// [`despawn_stage`].
pub fn reset_table_deco(state: Option<ResMut<TableDecoState>>) {
    let Some(mut state) = state else {
        return;
    };
    state.built = None;
    state.roots.clear();
}

/// Keeps the 3D theme decorations synchronized with [`ActiveTableTheme`] and
/// the settled table slab span.
#[allow(clippy::too_many_arguments)]
pub fn sync_table_deco(
    mut commands: Commands,
    duel: Res<Duel>,
    theme: Option<Res<ActiveTableTheme>>,
    mut state: ResMut<TableDecoState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut glow_tex: Local<Option<Handle<Image>>>,
) {
    let active = theme.as_deref().map_or(TableTheme::Standard, |t| t.0);
    let extent = duel.settled_layout().and_then(TableLayout::extent);
    let tearing = duel.tear.is_some();

    let (Some((min, max)), false) = (extent, tearing || active == TableTheme::Standard) else {
        despawn_deco(&mut commands, &mut state);
        return;
    };

    let reach = min.abs().max(max.abs());
    let span = (reach + Vec2::splat(SLAB_MARGIN)) * 2.0;
    #[expect(clippy::cast_possible_truncation)]
    let span_q = [
        (span.x * 100.0).round() as i32,
        (span.y * 100.0).round() as i32,
    ];
    if state.built == Some((active, span_q)) {
        return;
    }

    despawn_deco(&mut commands, &mut state);

    let glow_image = glow_tex
        .get_or_insert_with(|| images.add(radial_glow_image(64)))
        .clone();

    let mut roots = Vec::new();
    match active {
        TableTheme::Standard => {}
        TableTheme::Adventure(place) => adventure::spawn(
            &mut commands,
            &mut meshes,
            &mut materials,
            &glow_image,
            span,
            place,
            &mut roots,
        ),
        TableTheme::Ranked { tier } => {
            spawn_ranked_deco(
                &mut commands,
                &mut meshes,
                &mut materials,
                &glow_image,
                span,
                tier.min(11),
                &mut roots,
            );
        }
        TableTheme::Advent { door } => {
            spawn_advent_deco(
                &mut commands,
                &mut meshes,
                &mut materials,
                &glow_image,
                span,
                door,
                &mut roots,
            );
        }
    }

    state.built = Some((active, span_q));
    state.roots = roots;
}

fn despawn_deco(commands: &mut Commands, state: &mut TableDecoState) {
    for entity in state.roots.drain(..) {
        commands.entity(entity).despawn();
    }
    state.built = None;
}

/// Gently animates candle flames, additive glow halos, twinkling tree fairy
/// lights, and high-tier Ranked floating gems (respecting `reduce_motion`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn animate_table_deco(
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    quality: Option<Res<crate::quality::InUse>>,
    state: Res<TableDecoState>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut flames: Query<(&DecoFlame, &mut Transform), (Without<DecoGlow>, Without<DecoFloat>)>,
    mut glows: Query<
        (&DecoGlow, &MeshMaterial3d<StandardMaterial>, &mut Transform),
        (Without<DecoFlame>, Without<DecoFloat>),
    >,
    mut floats: Query<(&DecoFloat, &mut Transform), (Without<DecoFlame>, Without<DecoGlow>)>,
    mut was_still: Local<bool>,
) {
    if state.roots.is_empty() {
        *was_still = false;
        return;
    }
    let still = crate::quality::ambient_still(prefs.all().reduce_motion, quality.as_deref());
    if still && *was_still {
        return;
    }
    *was_still = still;
    let t = if still { 0.0 } else { time.elapsed_secs() };

    for (flame, mut tf) in &mut flames {
        let p = flame.phase;
        let flicker = if still {
            0.0
        } else {
            (t * 7.2 + p).sin() * 0.55
                + (t * 13.4 + p * 1.7).sin() * 0.30
                + (t * 4.1 + p * 2.3).cos() * 0.15
        };
        let sway_x = if still {
            0.0
        } else {
            (t * 3.8 + p).sin() * 0.012
        };
        let sway_z = if still {
            0.0
        } else {
            (t * 4.4 + p * 1.3).cos() * 0.010
        };
        tf.translation = flame.base_pos + Vec3::new(sway_x, flicker * 0.008, sway_z);
        tf.scale = Vec3::new(
            flame.base_scale.x * (1.0 - flicker * 0.06),
            flame.base_scale.y * (1.0 + flicker * 0.14),
            flame.base_scale.z * (1.0 - flicker * 0.06),
        );
    }

    for (glow, mat_handle, mut tf) in &mut glows {
        let wave = if still {
            0.55
        } else {
            let s = 0.5 + 0.5 * (t * glow.speed + glow.phase).sin();
            s * s
        };
        let alpha = glow.min_alpha + (glow.max_alpha - glow.min_alpha) * wave;
        if let Some(mut mat) = materials.get_mut(&mat_handle.0) {
            mat.base_color = Color::srgba(glow.rgb[0], glow.rgb[1], glow.rgb[2], alpha);
        }
        let scale_pulse = 0.90 + 0.22 * wave;
        tf.scale = glow.base_scale * scale_pulse;
    }

    for (flt, mut tf) in &mut floats {
        let bob = if still {
            0.0
        } else {
            (t * 1.65 + flt.phase).sin() * flt.bob_amp
        };
        tf.translation.y = flt.base_y + bob;
        if !still && flt.rot_speed.abs() > 1e-4 {
            tf.rotation = Quat::from_rotation_y(t * flt.rot_speed + flt.phase);
        }
    }
}

// ---- Shared Table Anchor Math (matches `felt.wesl` exactly!) --------------

/// Corner rail anchor on the rounded racetrack rail centerline (at ~32 deg so
/// all 4 corners remain visibly inside 16:9 / 16:10 widescreen duels while
/// staying strictly on the rail and `>= 1.35` units outside every playmat).
#[must_use]
pub fn corner_rail_anchors(span: Vec2) -> [(Vec2, f32); 4] {
    let half = span * 0.5;
    let corner = tabletop::table_corner(span);
    let r_mid = (corner - tabletop::RAIL_WIDTH * 0.5).max(0.25);
    let cx = (half.x - corner + r_mid * 0.927).max(1.0);
    let cy = (half.y - corner + r_mid * 0.375).max(1.0);
    let signs = [(-1.0_f32, 1.0_f32), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
    signs.map(|(sx, sy)| {
        let pos = Vec2::new(sx * cx, sy * cy);
        // World inward direction in XZ: `(-pos.x, pos.y)` because `to_world` negates Y into Z.
        let inward = Vec2::new(-sx * 0.927, sy * 0.375);
        let yaw = inward.x.atan2(inward.y);
        (pos, yaw)
    })
}

/// Left and right midfield rail centerline anchors (`ty == 0.0`).
#[must_use]
pub fn midfield_rail_anchors(span: Vec2) -> [(Vec2, f32); 2] {
    let mx = (span.x * 0.5 - tabletop::RAIL_WIDTH * 0.5).max(1.0);
    [
        (Vec2::new(-mx, 0.0), FRAC_PI_2),
        (Vec2::new(mx, 0.0), -FRAC_PI_2),
    ]
}

/// Four flanking outer-perimeter anchors for decorated Christmas trees
/// (strictly outside the table slab on the left & right flanks, visible in
/// 1440×900 and 1280×720 without obstructing any card, pile, or HUD).
#[must_use]
pub fn advent_tree_anchors(span: Vec2) -> [(Vec2, f32, bool); 4] {
    let half = span * 0.5;
    let corner = tabletop::table_corner(span);
    let tall_x = half.x + 1.10;
    let tall_y = (half.y - corner - 2.25).max(2.6);
    let mate_x = half.x + 1.55;
    let mate_y = (half.y - corner - 4.45).max(1.4);
    [
        (Vec2::new(-tall_x, tall_y), 0.28, true),
        (Vec2::new(tall_x, tall_y), -0.28, true),
        (Vec2::new(-mate_x, mate_y), 0.58, false),
        (Vec2::new(mate_x, mate_y), -0.58, false),
    ]
}

// ---- Procedural Analytically-Shaded 3D Mesh Builder -----------------------

#[derive(Clone, Copy)]
enum Finish {
    Matte,
    Metal { spec_power: f32, spec_gain: f32 },
    Crystal,
    Foliage,
    Wax { top_y: f32 },
    Emissive,
}

#[derive(Default)]
struct MeshBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

fn srgb_to_linear_channel(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.5);
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn srgb_to_linear(rgb: [f32; 3]) -> Vec3 {
    Vec3::new(
        srgb_to_linear_channel(rgb[0]),
        srgb_to_linear_channel(rgb[1]),
        srgb_to_linear_channel(rgb[2]),
    )
}

fn shade_vertex(pos: Vec3, normal: Vec3, base_srgb: [f32; 3], finish: Finish) -> [f32; 4] {
    let base = srgb_to_linear(base_srgb);
    if matches!(finish, Finish::Emissive) {
        return [base.x, base.y, base.z, 1.0];
    }
    let n = normal.try_normalize().unwrap_or(Vec3::Y);
    let key_dir = Vec3::new(-0.42, 0.80, 0.43).normalize();
    let rim_dir = Vec3::new(0.55, 0.45, -0.70).normalize();
    let view_dir = Vec3::new(0.0, 0.85, 0.52).normalize();
    let half_vec = (key_dir + view_dir).normalize();

    let ndl = n.dot(key_dir).max(0.0);
    let wrap_ndl = (n.dot(key_dir) * 0.5 + 0.5).clamp(0.0, 1.0);
    let rim = n.dot(rim_dir).max(0.0).powf(2.0);
    let hemi = (n.y * 0.5 + 0.5).clamp(0.0, 1.0);
    let ndh = n.dot(half_vec).max(0.0);

    let key_tint = Vec3::new(1.06, 0.99, 0.88);
    let sky_tint = Vec3::new(0.68, 0.80, 0.96);

    let lit = match finish {
        Finish::Matte => {
            let ambient = base * (0.36 + 0.30 * hemi);
            let diff = base * key_tint * (0.58 * wrap_ndl);
            let spec = Vec3::splat(0.04 * ndh.powf(12.0));
            ambient + diff + spec + base * sky_tint * (0.14 * rim)
        }
        Finish::Metal {
            spec_power,
            spec_gain,
        } => {
            let ambient = base * (0.26 + 0.34 * hemi);
            let diff = base * key_tint * (0.72 * ndl + 0.18 * wrap_ndl);
            let spec_col = base.lerp(Vec3::ONE, 0.52);
            let spec = spec_col * (spec_gain * ndh.powf(spec_power));
            let rim_light = base.lerp(sky_tint, 0.45) * (0.30 * rim);
            ambient + diff + spec + rim_light
        }
        Finish::Crystal => {
            let ambient = base * (0.44 + 0.28 * hemi);
            let diff = base * key_tint * (0.65 * ndl + 0.20);
            let spec = Vec3::ONE * (0.85 * ndh.powf(24.0));
            let fresnel = (1.0 - n.dot(view_dir).abs()).powf(2.2);
            let edge_glow = base.lerp(Vec3::ONE, 0.60) * (0.42 * fresnel);
            ambient + diff + spec + edge_glow
        }
        Finish::Foliage => {
            let ambient = base * (0.34 + 0.34 * hemi);
            let diff = base * key_tint * (0.68 * wrap_ndl);
            let rim_frost = Vec3::new(0.35, 0.48, 0.62) * (0.18 * rim);
            ambient + diff + rim_frost
        }
        Finish::Wax { top_y } => {
            let dist_top = (top_y - pos.y).max(0.0);
            let subsurf = (-dist_top * 4.2).exp();
            let warm_glow = Vec3::new(1.0, 0.52, 0.14) * (0.62 * subsurf);
            let ambient = base * (0.36 + 0.26 * hemi);
            let diff = base * key_tint * (0.56 * wrap_ndl);
            ambient + diff + warm_glow
        }
        Finish::Emissive => base,
    };

    [lit.x.min(1.8), lit.y.min(1.8), lit.z.min(1.8), 1.0]
}

impl MeshBuilder {
    fn push_tri(&mut self, a: Vec3, b: Vec3, c: Vec3, base_srgb: [f32; 3], finish: Finish) {
        let normal = (b - a).cross(c - a).try_normalize().unwrap_or(Vec3::Y);
        let idx = self.positions.len() as u32;
        for p in [a, b, c] {
            self.positions.push(p.to_array());
            self.normals.push(normal.to_array());
            self.uvs.push([0.5, 0.5]);
            self.colors.push(shade_vertex(p, normal, base_srgb, finish));
        }
        self.indices.extend_from_slice(&[idx, idx + 1, idx + 2]);
    }

    fn push_quad(
        &mut self,
        a: Vec3,
        b: Vec3,
        c: Vec3,
        d: Vec3,
        base_srgb: [f32; 3],
        finish: Finish,
    ) {
        self.push_tri(a, b, c, base_srgb, finish);
        self.push_tri(a, c, d, base_srgb, finish);
    }

    /// Beveled / tapered axis-aligned prism (frustum box) centered at `center`
    /// along X/Z, spanning `y0..y1`, tapering top by `top_scale`.
    #[allow(clippy::too_many_arguments)]
    fn add_tapered_box(
        &mut self,
        center: Vec2,
        y0: f32,
        y1: f32,
        half_xz: Vec2,
        top_scale: f32,
        yaw: f32,
        base_srgb: [f32; 3],
        finish: Finish,
    ) {
        let (sin_y, cos_y) = yaw.sin_cos();
        let rot =
            |x: f32, z: f32| Vec2::new(cos_y * x + sin_y * z, -sin_y * x + cos_y * z) + center;
        let bot_pts = [
            rot(-half_xz.x, -half_xz.y),
            rot(half_xz.x, -half_xz.y),
            rot(half_xz.x, half_xz.y),
            rot(-half_xz.x, half_xz.y),
        ];
        let top_pts = [
            rot(-half_xz.x * top_scale, -half_xz.y * top_scale),
            rot(half_xz.x * top_scale, -half_xz.y * top_scale),
            rot(half_xz.x * top_scale, half_xz.y * top_scale),
            rot(-half_xz.x * top_scale, half_xz.y * top_scale),
        ];
        let bot = bot_pts.map(|p| Vec3::new(p.x, y0, p.y));
        let top = top_pts.map(|p| Vec3::new(p.x, y1, p.y));
        // Top cap (CCW looking from +Y -> normal +Y).
        self.push_quad(top[0], top[3], top[2], top[1], base_srgb, finish);
        // 4 side faces (outward normals).
        for idx in 0..4 {
            let next = (idx + 1) % 4;
            self.push_quad(bot[idx], bot[next], top[next], top[idx], base_srgb, finish);
        }
    }

    /// Tapered cylinder / cone frustum centered at `center`, spanning `y0..y1`.
    #[allow(clippy::too_many_arguments)]
    fn add_frustum(
        &mut self,
        center: Vec2,
        y0: f32,
        y1: f32,
        r0: f32,
        r1: f32,
        sides: usize,
        base_srgb: [f32; 3],
        finish: Finish,
        cap_top: bool,
    ) {
        let sides = sides.max(3);
        let ring = |r: f32, y: f32, i: usize| {
            #[expect(clippy::cast_precision_loss)]
            let a = TAU * i as f32 / sides as f32;
            Vec3::new(center.x + r * a.cos(), y, center.y + r * a.sin())
        };
        let top_center = Vec3::new(center.x, y1, center.y);
        for i in 0..sides {
            let next = (i + 1) % sides;
            let b0 = ring(r0, y0, i);
            let b1 = ring(r0, y0, next);
            let t0 = ring(r1, y1, i);
            let t1 = ring(r1, y1, next);
            if r1 > 1e-4 {
                self.push_quad(b0, t0, t1, b1, base_srgb, finish);
                if cap_top {
                    self.push_tri(top_center, t1, t0, base_srgb, finish);
                }
            } else {
                self.push_tri(b0, top_center, b1, base_srgb, finish);
            }
        }
    }

    /// Faceted 3D gemstone / bipyramid crystal centered at `center`.
    #[allow(clippy::too_many_arguments)]
    fn add_crystal(
        &mut self,
        center: Vec3,
        radius: f32,
        height_up: f32,
        height_down: f32,
        sides: usize,
        yaw: f32,
        base_srgb: [f32; 3],
        finish: Finish,
    ) {
        let sides = sides.max(4);
        let top = center + Vec3::Y * height_up;
        let bot = center - Vec3::Y * height_down;
        let ring = |i: usize| {
            #[expect(clippy::cast_precision_loss)]
            let a = yaw + TAU * i as f32 / sides as f32;
            center + Vec3::new(radius * a.cos(), 0.0, radius * a.sin())
        };
        for i in 0..sides {
            let next = (i + 1) % sides;
            let p0 = ring(i);
            let p1 = ring(next);
            self.push_tri(p0, top, p1, base_srgb, finish);
            if height_down > 1e-4 {
                self.push_tri(p1, bot, p0, base_srgb, finish);
            }
        }
    }

    /// Low-poly faceted sphere (ornaments, holly berries, domed brass pins).
    fn add_bauble(&mut self, center: Vec3, radius: f32, base_srgb: [f32; 3], finish: Finish) {
        let stacks = 4usize;
        let slices = 8usize;
        let pt = |st: usize, sl: usize| {
            #[expect(clippy::cast_precision_loss)]
            let phi = PI * st as f32 / stacks as f32;
            #[expect(clippy::cast_precision_loss)]
            let theta = TAU * sl as f32 / slices as f32;
            center
                + Vec3::new(
                    radius * phi.sin() * theta.cos(),
                    radius * phi.cos(),
                    radius * phi.sin() * theta.sin(),
                )
        };
        for st in 0..stacks {
            for sl in 0..slices {
                let nsl = (sl + 1) % slices;
                let p00 = pt(st, sl);
                let p10 = pt(st + 1, sl);
                let p11 = pt(st + 1, nsl);
                let p01 = pt(st, nsl);
                if st > 0 {
                    self.push_tri(p00, p10, p01, base_srgb, finish);
                }
                if st + 1 < stacks {
                    self.push_tri(p01, p10, p11, base_srgb, finish);
                }
            }
        }
    }

    /// 3D beveled 5-point star standing upright on the XY plane (facing camera).
    fn add_upright_star(
        &mut self,
        center: Vec3,
        outer_r: f32,
        inner_r: f32,
        depth: f32,
        base_srgb: [f32; 3],
        finish: Finish,
    ) {
        let front = center + Vec3::Z * depth;
        let back = center - Vec3::Z * depth;
        let points = 10usize;
        let v = |i: usize| {
            #[expect(clippy::cast_precision_loss)]
            let a = FRAC_PI_2 + TAU * i as f32 / points as f32;
            let r = if i.is_multiple_of(2) {
                outer_r
            } else {
                inner_r
            };
            center + Vec3::new(r * a.cos(), r * a.sin(), 0.0)
        };
        for i in 0..points {
            let next = (i + 1) % points;
            let p0 = v(i);
            let p1 = v(next);
            self.push_tri(front, p0, p1, base_srgb, finish);
            self.push_tri(back, p1, p0, base_srgb, finish);
        }
    }

    /// Scalloped 12-point evergreen pine bough tier with frosted snow-dusted outer tips!
    #[allow(clippy::too_many_arguments)]
    fn add_pine_tier(
        &mut self,
        y_base: f32,
        y_top: f32,
        outer_r: f32,
        inner_r: f32,
        top_r: f32,
        rot_offset: f32,
        boughs: usize,
        pine_dark: [f32; 3],
        pine_tip: [f32; 3],
        snow_frost: [f32; 3],
    ) {
        let steps = boughs * 2;
        let apex = Vec3::new(0.0, y_top, 0.0);
        let ring_bot = |i: usize| {
            #[expect(clippy::cast_precision_loss)]
            let a = rot_offset + TAU * i as f32 / steps as f32;
            let is_tip = i.is_multiple_of(2);
            let r = if is_tip { outer_r } else { inner_r };
            let droop = if is_tip {
                -0.055 * outer_r
            } else {
                0.025 * outer_r
            };
            Vec3::new(r * a.cos(), y_base + droop, r * a.sin())
        };
        let ring_top = |i: usize| {
            #[expect(clippy::cast_precision_loss)]
            let a = rot_offset + TAU * i as f32 / steps as f32;
            Vec3::new(top_r * a.cos(), y_top, top_r * a.sin())
        };
        for i in 0..steps {
            let next = (i + 1) % steps;
            let b0 = ring_bot(i);
            let b1 = ring_bot(next);
            // Alternate rich spruce body and frost-kissed outer ridge.
            let col = if i.is_multiple_of(2) {
                pine_tip
            } else {
                pine_dark
            };
            if top_r > 0.01 {
                let t0 = ring_top(i);
                let t1 = ring_top(next);
                self.push_quad(b0, t0, t1, b1, col, Finish::Foliage);
            } else {
                self.push_tri(b0, apex, b1, col, Finish::Foliage);
            }
            // Delicate snow-frost cap riding on every outer bough tip!
            if i.is_multiple_of(2) {
                let mid_up = b0.lerp(apex, 0.28) + Vec3::Y * 0.015;
                let left_s = b0.lerp(ring_bot((i + steps - 1) % steps), 0.36) + Vec3::Y * 0.012;
                let right_s = b0.lerp(b1, 0.36) + Vec3::Y * 0.012;
                self.push_tri(
                    b0 + Vec3::Y * 0.014,
                    right_s,
                    mid_up,
                    snow_frost,
                    Finish::Matte,
                );
                self.push_tri(
                    b0 + Vec3::Y * 0.014,
                    mid_up,
                    left_s,
                    snow_frost,
                    Finish::Matte,
                );
            }
        }
    }

    fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_indices(Indices::U32(self.indices))
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
    }
}

/// Generates a soft radial falloff glow texture for additive flame & gem halos.
fn radial_glow_image(size: u32) -> Image {
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    #[expect(clippy::cast_precision_loss)]
    let half = (size as f32 - 1.0) * 0.5;
    for y in 0..size {
        for x in 0..size {
            #[expect(clippy::cast_precision_loss)]
            let dx = (x as f32 - half) / half;
            #[expect(clippy::cast_precision_loss)]
            let dy = (y as f32 - half) / half;
            let r = (dx * dx + dy * dy).sqrt().clamp(0.0, 1.0);
            let falloff = (1.0 - r).powf(2.4);
            #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let a = (falloff * 255.0).round().clamp(0.0, 255.0) as u8;
            rgba.extend_from_slice(&[255, 255, 255, a]);
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = bevy::image::ImageSampler::linear();
    img
}

// ---- Ranked 3D Tier Palettes & Sculptures (`Paper` 0 .. `Champion` 10) ----

struct RankedPalette {
    metal: [f32; 3],
    dark: [f32; 3],
    gem: [f32; 3],
    glow: [f32; 3],
}

const fn ranked_palette(tier: u8) -> RankedPalette {
    match tier {
        0 => RankedPalette {
            // Paper: warm cream parchment & waxed twine
            metal: [0.80, 0.73, 0.58],
            dark: [0.46, 0.40, 0.30],
            gem: [0.92, 0.86, 0.72],
            glow: [0.90, 0.84, 0.68],
        },
        1 => RankedPalette {
            // Wood: carved oak/walnut & antique brass pins
            metal: [0.56, 0.35, 0.19],
            dark: [0.27, 0.16, 0.08],
            gem: [0.88, 0.66, 0.30],
            glow: [0.86, 0.64, 0.30],
        },
        2 => RankedPalette {
            // Iron: forged dark iron & brushed steel rivets
            metal: [0.44, 0.49, 0.54],
            dark: [0.20, 0.23, 0.26],
            gem: [0.76, 0.83, 0.89],
            glow: [0.70, 0.80, 0.88],
        },
        3 => RankedPalette {
            // Bronze: burnished bronze & verdigris patina
            metal: [0.77, 0.48, 0.27],
            dark: [0.38, 0.22, 0.12],
            gem: [0.32, 0.66, 0.58],
            glow: [0.45, 0.76, 0.66],
        },
        4 => RankedPalette {
            // Silver: gleaming brushed silver & ice sapphire
            metal: [0.80, 0.86, 0.93],
            dark: [0.42, 0.48, 0.56],
            gem: [0.46, 0.76, 0.98],
            glow: [0.60, 0.84, 1.00],
        },
        5 => RankedPalette {
            // Gold: gleaming burnished gold & sunlit amber
            metal: [0.96, 0.73, 0.26],
            dark: [0.52, 0.36, 0.10],
            gem: [1.00, 0.90, 0.48],
            glow: [1.00, 0.82, 0.36],
        },
        6 => RankedPalette {
            // Platinum: lustrous teal-platinum & radiant aqua-emerald
            metal: [0.80, 0.92, 0.90],
            dark: [0.36, 0.50, 0.50],
            gem: [0.26, 0.94, 0.80],
            glow: [0.36, 0.96, 0.84],
        },
        7 => RankedPalette {
            // Diamond: crystal silver-azure & faceted diamond spire
            metal: [0.68, 0.86, 0.99],
            dark: [0.26, 0.42, 0.58],
            gem: [0.34, 0.82, 1.00],
            glow: [0.48, 0.88, 1.00],
        },
        8 => RankedPalette {
            // Master: gilded royal alloy & arcane amethyst obelisk
            metal: [0.88, 0.70, 0.40],
            dark: [0.26, 0.16, 0.34],
            gem: [0.76, 0.40, 1.00],
            glow: [0.82, 0.48, 1.00],
        },
        9 => RankedPalette {
            // Grandmaster: imperial rose-gold & crimson ruby crown
            metal: [0.92, 0.62, 0.48],
            dark: [0.32, 0.13, 0.16],
            gem: [0.98, 0.22, 0.36],
            glow: [1.00, 0.36, 0.44],
        },
        10 => RankedPalette {
            // Champion: sovereign gilded crown & pearlescent nacre crystal
            metal: [0.99, 0.84, 0.44],
            dark: [0.54, 0.38, 0.12],
            gem: [0.92, 0.97, 1.00],
            glow: [1.00, 0.92, 0.64],
        },
        _ => RankedPalette {
            // Unranked (11): clean placement slate & antique brass
            metal: [0.52, 0.56, 0.62],
            dark: [0.26, 0.29, 0.34],
            gem: [0.78, 0.68, 0.48],
            glow: [0.76, 0.68, 0.52],
        },
    }
}

/// Builds the procedural 3D corner crest mesh for Ranked `tier` (`0..=11`).
/// Height, ornament count, wings, gems, and heraldic crown finials escalate
/// cleanly from humble `Paper (0)` to imperial `Champion (10)`.
#[allow(clippy::too_many_lines)]
#[must_use]
pub fn build_ranked_corner_mesh(tier: u8) -> Mesh {
    let pal = ranked_palette(tier);
    let mut b = MeshBuilder::default();
    let metal_finish = if tier == 0 || tier == 1 {
        Finish::Matte
    } else if tier == 2 || tier == 11 {
        Finish::Metal {
            spec_power: 16.0,
            spec_gain: 0.35,
        }
    } else if tier <= 4 {
        Finish::Metal {
            spec_power: 22.0,
            spec_gain: 0.52,
        }
    } else {
        Finish::Metal {
            spec_power: 28.0,
            spec_gain: 0.72,
        }
    };

    match tier {
        // Placement / Unranked (11): modest flat slate cap + single antique pin.
        11 => {
            b.add_tapered_box(
                Vec2::ZERO,
                0.0,
                0.07,
                Vec2::new(0.28, 0.20),
                0.82,
                0.0,
                pal.metal,
                metal_finish,
            );
            b.add_bauble(Vec3::new(0.0, 0.08, 0.0), 0.045, pal.gem, metal_finish);
        }
        // Tier 0 (Paper): clean folded cream-parchment corner binding tab & twine tack.
        0 => {
            b.add_tapered_box(
                Vec2::ZERO,
                0.0,
                0.070,
                Vec2::new(0.44, 0.25),
                0.88,
                0.0,
                pal.metal,
                Finish::Matte,
            );
            b.add_tapered_box(
                Vec2::new(0.0, 0.03),
                0.070,
                0.105,
                Vec2::new(0.27, 0.16),
                0.85,
                0.0,
                pal.gem,
                Finish::Matte,
            );
            b.add_bauble(Vec3::new(0.0, 0.115, 0.02), 0.048, pal.dark, Finish::Matte);
        }
        // Tier 1 (Wood): carved oak/walnut corner timber cap + 3 domed brass pins.
        1 => {
            b.add_tapered_box(
                Vec2::ZERO,
                0.0,
                0.115,
                Vec2::new(0.50, 0.28),
                0.82,
                0.0,
                pal.dark,
                Finish::Matte,
            );
            b.add_tapered_box(
                Vec2::ZERO,
                0.115,
                0.175,
                Vec2::new(0.38, 0.21),
                0.84,
                0.0,
                pal.metal,
                Finish::Matte,
            );
            let brass = Finish::Metal {
                spec_power: 22.0,
                spec_gain: 0.65,
            };
            b.add_bauble(Vec3::new(0.0, 0.195, 0.0), 0.078, pal.gem, brass);
            b.add_bauble(Vec3::new(-0.29, 0.13, -0.02), 0.055, pal.gem, brass);
            b.add_bauble(Vec3::new(0.29, 0.13, -0.02), 0.055, pal.gem, brass);
        }
        // Tier 2 (Iron): forged dark-iron corner armor plate + 5 raised steel rivets.
        2 => {
            b.add_tapered_box(
                Vec2::ZERO,
                0.0,
                0.11,
                Vec2::new(0.46, 0.26),
                0.82,
                0.0,
                pal.dark,
                metal_finish,
            );
            b.add_tapered_box(
                Vec2::new(-0.34, -0.04),
                0.0,
                0.095,
                Vec2::new(0.24, 0.17),
                0.82,
                0.16,
                pal.metal,
                metal_finish,
            );
            b.add_tapered_box(
                Vec2::new(0.34, -0.04),
                0.0,
                0.095,
                Vec2::new(0.24, 0.17),
                0.82,
                -0.16,
                pal.metal,
                metal_finish,
            );
            b.add_tapered_box(
                Vec2::ZERO,
                0.11,
                0.21,
                Vec2::new(0.30, 0.20),
                0.72,
                0.0,
                pal.metal,
                metal_finish,
            );
            for (rx, ry, rz) in [
                (0.0, 0.23, 0.0),
                (-0.36, 0.105, -0.04),
                (0.36, 0.105, -0.04),
                (-0.18, 0.12, 0.08),
                (0.18, 0.12, 0.08),
            ] {
                b.add_bauble(Vec3::new(rx, ry, rz), 0.045, pal.gem, metal_finish);
            }
        }
        // Tier 3 (Bronze) & Tier 4 (Silver): sculpted chamfered corner brackets + recessed/raised jewel.
        3 | 4 => {
            let h_scale = if tier == 4 { 1.18 } else { 1.0 };
            b.add_tapered_box(
                Vec2::ZERO,
                0.0,
                0.12 * h_scale,
                Vec2::new(0.50, 0.29),
                0.78,
                0.0,
                pal.dark,
                metal_finish,
            );
            b.add_tapered_box(
                Vec2::new(-0.42, -0.06),
                0.0,
                0.11 * h_scale,
                Vec2::new(0.30, 0.17),
                0.76,
                0.22,
                pal.metal,
                metal_finish,
            );
            b.add_tapered_box(
                Vec2::new(0.42, -0.06),
                0.0,
                0.11 * h_scale,
                Vec2::new(0.30, 0.17),
                0.76,
                -0.22,
                pal.metal,
                metal_finish,
            );
            b.add_tapered_box(
                Vec2::ZERO,
                0.12 * h_scale,
                0.21 * h_scale,
                Vec2::new(0.30, 0.22),
                0.68,
                0.0,
                pal.metal,
                metal_finish,
            );
            b.add_crystal(
                Vec3::new(0.0, 0.21 * h_scale, 0.02),
                if tier == 4 { 0.145 } else { 0.125 },
                if tier == 4 { 0.13 } else { 0.085 },
                0.02,
                6,
                0.0,
                pal.gem,
                Finish::Crystal,
            );
            if tier == 4 {
                // Silver adds gleaming stepped cheek blades.
                b.add_tapered_box(
                    Vec2::new(-0.28, 0.02),
                    0.12,
                    0.20,
                    Vec2::new(0.14, 0.09),
                    0.60,
                    0.35,
                    pal.metal,
                    metal_finish,
                );
                b.add_tapered_box(
                    Vec2::new(0.28, 0.02),
                    0.12,
                    0.20,
                    Vec2::new(0.14, 0.09),
                    0.60,
                    -0.35,
                    pal.metal,
                    metal_finish,
                );
            }
        }
        // Tier 5 (Gold) & Tier 6 (Platinum): articulated corner medallions with swept filigree wings & faceted gem.
        5 | 6 => {
            let plat = tier == 6;
            b.add_frustum(
                Vec2::ZERO,
                0.0,
                0.13,
                0.44,
                0.36,
                8,
                pal.dark,
                metal_finish,
                true,
            );
            b.add_frustum(
                Vec2::ZERO,
                0.13,
                0.24,
                0.34,
                0.25,
                8,
                pal.metal,
                metal_finish,
                true,
            );
            // Swept articulated wings curving along both rail edges.
            for side in [-1.0_f32, 1.0] {
                b.add_tapered_box(
                    Vec2::new(side * 0.48, -0.07),
                    0.0,
                    0.13,
                    Vec2::new(0.36, 0.18),
                    0.72,
                    -side * 0.24,
                    pal.metal,
                    metal_finish,
                );
                b.add_tapered_box(
                    Vec2::new(side * 0.38, -0.02),
                    0.13,
                    0.23,
                    Vec2::new(0.24, 0.10),
                    0.56,
                    -side * 0.28,
                    pal.metal,
                    metal_finish,
                );
                b.add_crystal(
                    Vec3::new(side * 0.44, 0.23, -0.03),
                    0.075,
                    0.08,
                    0.01,
                    4,
                    0.0,
                    pal.gem,
                    Finish::Crystal,
                );
            }
            // Central raised faceted medallion gem.
            b.add_crystal(
                Vec3::new(0.0, 0.24, 0.0),
                if plat { 0.19 } else { 0.17 },
                if plat { 0.24 } else { 0.18 },
                0.02,
                8,
                0.0,
                pal.gem,
                Finish::Crystal,
            );
            // 4 gilded bezel prongs embracing the center gem.
            for k in 0..4 {
                let a = FRAC_PI_2 * k as f32 + PI * 0.25;
                b.add_tapered_box(
                    Vec2::new(a.cos() * 0.21, a.sin() * 0.21),
                    0.18,
                    0.34,
                    Vec2::new(0.042, 0.042),
                    0.45,
                    a,
                    pal.metal,
                    metal_finish,
                );
            }
        }
        // Tier 7 (Diamond) & Tier 8 (Master): multi-layered 3D escutcheons with rising crystal/amethyst spires!
        7 | 8 => {
            let master = tier == 8;
            b.add_frustum(
                Vec2::ZERO,
                0.0,
                0.14,
                0.52,
                0.44,
                8,
                pal.dark,
                metal_finish,
                true,
            );
            b.add_frustum(
                Vec2::ZERO,
                0.14,
                0.28,
                0.40,
                0.30,
                8,
                pal.metal,
                metal_finish,
                true,
            );
            // Layered swept triple wings.
            for side in [-1.0_f32, 1.0] {
                b.add_tapered_box(
                    Vec2::new(side * 0.54, -0.08),
                    0.0,
                    0.15,
                    Vec2::new(0.42, 0.19),
                    0.70,
                    -side * 0.26,
                    pal.dark,
                    metal_finish,
                );
                b.add_tapered_box(
                    Vec2::new(side * 0.48, -0.05),
                    0.14,
                    0.27,
                    Vec2::new(0.32, 0.12),
                    0.54,
                    -side * 0.28,
                    pal.metal,
                    metal_finish,
                );
                b.add_tapered_box(
                    Vec2::new(side * 0.34, 0.02),
                    0.25,
                    0.42,
                    Vec2::new(0.14, 0.08),
                    0.35,
                    -side * 0.36,
                    pal.metal,
                    metal_finish,
                );
                // Flanking crystal shards angling outward.
                b.add_crystal(
                    Vec3::new(side * 0.34, 0.30, -0.02),
                    0.095,
                    if master { 0.30 } else { 0.28 },
                    0.04,
                    6,
                    side * 0.3,
                    pal.gem,
                    Finish::Crystal,
                );
            }
            // Sculpted collar bezel cradling the tall central crystal/obelisk.
            for k in 0..6 {
                #[expect(clippy::cast_precision_loss)]
                let a = TAU * k as f32 / 6.0;
                b.add_tapered_box(
                    Vec2::new(a.cos() * 0.24, a.sin() * 0.24),
                    0.24,
                    0.46,
                    Vec2::new(0.048, 0.042),
                    0.38,
                    a,
                    pal.metal,
                    metal_finish,
                );
            }
            // Tall faceted central Diamond / Arcane Amethyst spire!
            b.add_crystal(
                Vec3::new(0.0, 0.34, 0.0),
                0.20,
                if master { 0.50 } else { 0.42 },
                0.08,
                6,
                0.0,
                pal.gem,
                Finish::Crystal,
            );
        }
        // Tier 9 (Grandmaster) & Tier 10 (Champion): sculpted imperial heraldic crowns & sovereign finials!
        _ => {
            let champ = tier == 10;
            // Grand 3-tiered sculpted plinth.
            b.add_frustum(
                Vec2::ZERO,
                0.0,
                0.15,
                0.58,
                0.50,
                10,
                pal.dark,
                metal_finish,
                true,
            );
            b.add_frustum(
                Vec2::ZERO,
                0.15,
                0.29,
                0.46,
                0.36,
                10,
                pal.metal,
                metal_finish,
                true,
            );
            b.add_frustum(
                Vec2::ZERO,
                0.29,
                0.40,
                0.34,
                0.27,
                10,
                pal.dark,
                metal_finish,
                true,
            );
            // Wide sweeping imperial heraldic wings.
            for side in [-1.0_f32, 1.0] {
                b.add_tapered_box(
                    Vec2::new(side * 0.62, -0.10),
                    0.0,
                    0.16,
                    Vec2::new(0.48, 0.20),
                    0.72,
                    -side * 0.26,
                    pal.dark,
                    metal_finish,
                );
                b.add_tapered_box(
                    Vec2::new(side * 0.56, -0.06),
                    0.15,
                    0.30,
                    Vec2::new(0.38, 0.13),
                    0.54,
                    -side * 0.28,
                    pal.metal,
                    metal_finish,
                );
                b.add_tapered_box(
                    Vec2::new(side * 0.42, 0.00),
                    0.28,
                    0.48,
                    Vec2::new(0.22, 0.09),
                    0.34,
                    -side * 0.34,
                    pal.metal,
                    metal_finish,
                );
                if champ {
                    b.add_tapered_box(
                        Vec2::new(side * 0.28, 0.06),
                        0.40,
                        0.64,
                        Vec2::new(0.12, 0.07),
                        0.28,
                        -side * 0.40,
                        pal.metal,
                        metal_finish,
                    );
                }
                // Flanking wing gems.
                b.add_crystal(
                    Vec3::new(side * 0.44, 0.34, -0.04),
                    0.10,
                    0.28,
                    0.04,
                    6,
                    0.0,
                    pal.gem,
                    Finish::Crystal,
                );
            }
            // Sculpted 3D Imperial Crown ring with 5 (GM) or 7 (Champion) upright gilded tines!
            let tines = if champ { 7usize } else { 5usize };
            for k in 0..tines {
                #[expect(clippy::cast_precision_loss)]
                let a = TAU * k as f32 / tines as f32;
                let r = 0.27;
                let tine_h = if champ {
                    if k.is_multiple_of(2) { 0.80 } else { 0.66 }
                } else {
                    0.68
                };
                b.add_tapered_box(
                    Vec2::new(a.cos() * r, a.sin() * r),
                    0.34,
                    tine_h,
                    Vec2::new(0.056, 0.048),
                    0.26,
                    a,
                    pal.metal,
                    metal_finish,
                );
                // Tiny jewelled finial pearl at tip of each crown tine!
                b.add_bauble(
                    Vec3::new(a.cos() * r, tine_h + 0.035, a.sin() * r),
                    0.038,
                    pal.gem,
                    Finish::Crystal,
                );
            }
            // Sovereign central faceted crystal spire rising proudly from the crown!
            b.add_crystal(
                Vec3::new(0.0, 0.46, 0.0),
                if champ { 0.23 } else { 0.21 },
                if champ { 0.68 } else { 0.54 },
                0.10,
                8,
                0.0,
                pal.gem,
                Finish::Crystal,
            );
            // Champion adds a radiant golden crown-star finial atop the spire!
            if champ {
                b.add_upright_star(
                    Vec3::new(0.0, 1.18, 0.0),
                    0.14,
                    0.06,
                    0.03,
                    pal.metal,
                    Finish::Emissive,
                );
            }
        }
    }

    b.build()
}

/// Builds the procedural 3D midfield side-rail standard/clasp for Ranked tiers `1..=10`.
#[must_use]
pub fn build_ranked_midfield_mesh(tier: u8) -> Mesh {
    let pal = ranked_palette(tier);
    let mut b = MeshBuilder::default();
    let finish = if tier <= 1 {
        Finish::Matte
    } else {
        Finish::Metal {
            spec_power: 24.0,
            spec_gain: if tier >= 5 { 0.68 } else { 0.42 },
        }
    };
    let h = 0.09 + f32::from(tier) * 0.028;
    let w = 0.30 + f32::from(tier) * 0.035;
    b.add_tapered_box(
        Vec2::ZERO,
        0.0,
        h * 0.65,
        Vec2::new(w, 0.22),
        0.80,
        0.0,
        pal.dark,
        finish,
    );
    b.add_tapered_box(
        Vec2::ZERO,
        h * 0.65,
        h,
        Vec2::new(w * 0.72, 0.15),
        0.70,
        0.0,
        pal.metal,
        finish,
    );
    if tier >= 4 {
        b.add_crystal(
            Vec3::new(0.0, h, 0.0),
            0.09 + f32::from(tier - 4) * 0.012,
            0.10 + f32::from(tier - 4) * 0.045,
            0.02,
            6,
            0.0,
            pal.gem,
            Finish::Crystal,
        );
    } else {
        b.add_bauble(Vec3::new(0.0, h + 0.02, 0.0), 0.045, pal.gem, finish);
    }
    if tier >= 7 {
        for side in [-1.0_f32, 1.0] {
            b.add_tapered_box(
                Vec2::new(side * (w * 0.68), 0.0),
                h * 0.5,
                h * 1.45,
                Vec2::new(0.11, 0.07),
                0.35,
                side * 0.25,
                pal.metal,
                finish,
            );
        }
    }
    b.build()
}

#[allow(clippy::too_many_lines)]
fn spawn_ranked_deco(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    glow_image: &Handle<Image>,
    span: Vec2,
    tier: u8,
    roots: &mut Vec<Entity>,
) {
    let pal = ranked_palette(tier);
    let opaque_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        ..default()
    });

    let corner_mesh = meshes.add(build_ranked_corner_mesh(tier));
    let glow_quad = (6..=10)
        .contains(&tier)
        .then(|| meshes.add(Rectangle::new(1.0, 1.0)));

    for (idx, (anchor, yaw)) in corner_rail_anchors(span).into_iter().enumerate() {
        let root = commands
            .spawn((
                DuelStage,
                TableDeco,
                Pickable::IGNORE,
                Mesh3d(corner_mesh.clone()),
                MeshMaterial3d(opaque_mat.clone()),
                Transform::from_translation(to_world(anchor, TABLE_Y))
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ))
            .id();
        roots.push(root);

        // Soft animated additive prism/arcane/sovereign aura for Platinum (6) .. Champion (10).
        if let Some(ref quad) = glow_quad {
            let (glow_y, glow_size, max_a) = match tier {
                6 => (0.42, 0.95, 0.30),
                7 => (0.64, 1.35, 0.45),
                8 => (0.72, 1.50, 0.52),
                9 => (0.86, 1.75, 0.60),
                _ => (1.02, 2.05, 0.72),
            };
            let glow_mat = materials.add(StandardMaterial {
                base_color: Color::srgba(pal.glow[0], pal.glow[1], pal.glow[2], max_a),
                base_color_texture: Some(glow_image.clone()),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                depth_bias: sort_bias(0.04),
                ..default()
            });
            #[expect(clippy::cast_precision_loss)]
            let phase = idx as f32 * 1.57;
            let halo = commands
                .spawn((
                    DuelStage,
                    TableDeco,
                    Pickable::IGNORE,
                    Mesh3d(quad.clone()),
                    MeshMaterial3d(glow_mat),
                    Transform::from_xyz(0.0, glow_y, 0.0)
                        .with_rotation(Quat::from_rotation_x(-0.95))
                        .with_scale(Vec3::splat(glow_size)),
                    DecoGlow {
                        phase,
                        speed: 1.5,
                        min_alpha: max_a * 0.55,
                        max_alpha: max_a,
                        rgb: pal.glow,
                        base_scale: Vec3::splat(glow_size),
                    },
                ))
                .id();
            commands.entity(root).add_child(halo);
        }

        // Subtle hovering enchanted sovereign shard ring for Master (8) .. Champion (10).
        if (8..=10).contains(&tier) {
            let mut ring_b = MeshBuilder::default();
            let ring_n = if tier == 10 { 8 } else { 6 };
            for k in 0..ring_n {
                #[expect(clippy::cast_precision_loss)]
                let a = TAU * k as f32 / ring_n as f32;
                let r = if tier == 10 { 0.36 } else { 0.31 };
                ring_b.add_crystal(
                    Vec3::new(a.cos() * r, 0.0, a.sin() * r),
                    0.036,
                    0.075,
                    0.055,
                    4,
                    a,
                    pal.gem,
                    Finish::Crystal,
                );
            }
            let float_y = if tier == 10 {
                0.92
            } else if tier == 9 {
                0.78
            } else {
                0.68
            };
            #[expect(clippy::cast_precision_loss)]
            let phase = idx as f32 * 1.4;
            let ring = commands
                .spawn((
                    DuelStage,
                    TableDeco,
                    Pickable::IGNORE,
                    Mesh3d(meshes.add(ring_b.build())),
                    MeshMaterial3d(opaque_mat.clone()),
                    Transform::from_xyz(0.0, float_y, 0.0),
                    DecoFloat {
                        phase,
                        base_y: float_y,
                        bob_amp: 0.035,
                        rot_speed: 0.45,
                    },
                ))
                .id();
            commands.entity(root).add_child(ring);
        }
    }

    // Midfield left & right rail clasps/standards for Wood (1) .. Champion (10).
    if (1..=10).contains(&tier) {
        let mid_mesh = meshes.add(build_ranked_midfield_mesh(tier));
        for (idx, (anchor, yaw)) in midfield_rail_anchors(span).into_iter().enumerate() {
            let root = commands
                .spawn((
                    DuelStage,
                    TableDeco,
                    Pickable::IGNORE,
                    Mesh3d(mid_mesh.clone()),
                    MeshMaterial3d(opaque_mat.clone()),
                    Transform::from_translation(to_world(anchor, TABLE_Y))
                        .with_rotation(Quat::from_rotation_y(yaw)),
                ))
                .id();
            roots.push(root);

            if let Some(ref quad) = glow_quad {
                let glow_mat = materials.add(StandardMaterial {
                    base_color: Color::srgba(pal.glow[0], pal.glow[1], pal.glow[2], 0.34),
                    base_color_texture: Some(glow_image.clone()),
                    alpha_mode: AlphaMode::Add,
                    unlit: true,
                    depth_bias: sort_bias(0.04),
                    ..default()
                });
                #[expect(clippy::cast_precision_loss)]
                let phase = idx as f32 * 2.1 + 0.7;
                let halo = commands
                    .spawn((
                        DuelStage,
                        TableDeco,
                        Pickable::IGNORE,
                        Mesh3d(quad.clone()),
                        MeshMaterial3d(glow_mat),
                        Transform::from_xyz(0.0, 0.50, 0.0)
                            .with_rotation(Quat::from_rotation_x(-0.95))
                            .with_scale(Vec3::splat(1.05)),
                        DecoGlow {
                            phase,
                            speed: 1.35,
                            min_alpha: 0.18,
                            max_alpha: 0.42,
                            rgb: pal.glow,
                            base_scale: Vec3::splat(1.05),
                        },
                    ))
                    .id();
                commands.entity(root).add_child(halo);
            }
        }
    }
}

// ---- Festive Christmas Advent 3D Props (Glowing Candles & Trees!) ---------

/// Candle layout inside one cluster: `(offset_xz, radius, height, wax_srgb)`.
struct CandleSpec {
    off: Vec2,
    r: f32,
    h: f32,
    color: [f32; 3],
}

const CORNER_CANDLES: [CandleSpec; 3] = [
    CandleSpec {
        off: Vec2::new(-0.08, -0.02),
        r: 0.115,
        h: 0.80,
        color: [0.97, 0.92, 0.80], // warm ivory beeswax
    },
    CandleSpec {
        off: Vec2::new(0.15, 0.05),
        r: 0.100,
        h: 0.56,
        color: [0.78, 0.14, 0.18], // festive crimson wax
    },
    CandleSpec {
        off: Vec2::new(-0.18, 0.14),
        r: 0.088,
        h: 0.40,
        color: [0.96, 0.90, 0.76], // short ivory beeswax
    },
];

const MIDFIELD_CANDLES: [CandleSpec; 2] = [
    CandleSpec {
        off: Vec2::new(-0.09, 0.0),
        r: 0.105,
        h: 0.68,
        color: [0.97, 0.92, 0.80],
    },
    CandleSpec {
        off: Vec2::new(0.13, 0.02),
        r: 0.092,
        h: 0.46,
        color: [0.78, 0.14, 0.18],
    },
];

/// Builds a burnished-gold drip saucer, holly garnish, and wax pillars (with
/// molten rims & dark wicks) into one vertex-shaded mesh.
fn build_candle_cluster_mesh(specs: &[CandleSpec]) -> Mesh {
    let mut b = MeshBuilder::default();
    let brass = [0.92, 0.74, 0.34];
    let brass_dark = [0.50, 0.36, 0.12];
    let metal = Finish::Metal {
        spec_power: 24.0,
        spec_gain: 0.65,
    };
    let saucer_r = if specs.len() >= 3 { 0.40 } else { 0.32 };
    b.add_frustum(
        Vec2::ZERO,
        0.0,
        0.035,
        saucer_r * 0.86,
        saucer_r,
        14,
        brass_dark,
        metal,
        true,
    );
    b.add_frustum(
        Vec2::ZERO,
        0.035,
        0.062,
        saucer_r,
        saucer_r * 0.92,
        14,
        brass,
        metal,
        true,
    );

    // Evergreen holly garnish & crimson berries tucked at saucer edge.
    let holly = [0.10, 0.36, 0.18];
    let berry = [0.92, 0.14, 0.18];
    for (lx, lz, yaw) in [(0.22, 0.20, 0.5), (0.04, 0.28, -0.3)] {
        b.add_tapered_box(
            Vec2::new(lx, lz),
            0.055,
            0.09,
            Vec2::new(0.11, 0.055),
            0.55,
            yaw,
            holly,
            Finish::Foliage,
        );
    }
    for (bx, bz) in [(0.16, 0.24), (0.11, 0.27), (0.20, 0.26)] {
        b.add_bauble(Vec3::new(bx, 0.095, bz), 0.034, berry, Finish::Crystal);
    }

    for spec in specs {
        let base_y = 0.06;
        let top_y = base_y + spec.h;
        // Wax pillar body with warm top subsurface scatter glow.
        b.add_frustum(
            spec.off,
            base_y,
            top_y,
            spec.r,
            spec.r * 0.96,
            12,
            spec.color,
            Finish::Wax { top_y },
            true,
        );
        // Molten wax rim collar near the top.
        b.add_frustum(
            spec.off,
            top_y - 0.03,
            top_y + 0.015,
            spec.r * 1.05,
            spec.r * 0.94,
            12,
            [1.0, 0.94, 0.82],
            Finish::Wax {
                top_y: top_y + 0.02,
            },
            true,
        );
        // Dark charred wick.
        b.add_frustum(
            spec.off,
            top_y,
            top_y + 0.055,
            0.014,
            0.010,
            6,
            [0.14, 0.10, 0.08],
            Finish::Matte,
            true,
        );
    }

    b.build()
}

/// Sculpted 3D teardrop candle flame mesh (bright white-gold inner core +
/// luminous warm amber outer shell).
fn build_candle_flame_mesh() -> Mesh {
    let mut b = MeshBuilder::default();
    // Outer warm flame teardrop.
    b.add_crystal(
        Vec3::new(0.0, 0.055, 0.0),
        0.052,
        0.165,
        0.055,
        8,
        0.0,
        [1.0, 0.68, 0.18],
        Finish::Emissive,
    );
    // Inner blazing white-gold core.
    b.add_crystal(
        Vec3::new(0.0, 0.042, 0.0),
        0.030,
        0.100,
        0.036,
        8,
        0.4,
        [1.0, 0.96, 0.78],
        Finish::Emissive,
    );
    b.build()
}

struct GiftSpec {
    pos: Vec2,
    half_xz: Vec2,
    height: f32,
    yaw: f32,
    box_col: [f32; 3],
    rib_col: [f32; 3],
}

/// Builds a lush decorated 3D Christmas tree: snowy pedestal & mahogany pot,
/// trunk, 5 scalloped evergreen pine bough tiers with frost-dusted tips,
/// colorful glossy ornaments, gold garland beads, gift boxes at the base,
/// and a glowing 3D golden 5-point star topper!
#[allow(clippy::too_many_lines)]
#[must_use]
pub fn build_christmas_tree_mesh(tall: bool, finale: bool) -> (Mesh, Vec<(Vec3, [f32; 3])>, f32) {
    let mut b = MeshBuilder::default();
    let s = if tall { 1.0 } else { 0.84 };

    // Grounded winter snow mound + carved mahogany & burnished gold planter pot.
    b.add_frustum(
        Vec2::ZERO,
        -0.85,
        -0.58,
        0.88 * s,
        0.68 * s,
        14,
        [0.46, 0.56, 0.70],
        Finish::Matte,
        true,
    );
    b.add_frustum(
        Vec2::ZERO,
        -0.62,
        -0.04,
        0.36 * s,
        0.44 * s,
        12,
        [0.34, 0.10, 0.10],
        Finish::Matte,
        true,
    );
    b.add_frustum(
        Vec2::ZERO,
        -0.08,
        0.02,
        0.46 * s,
        0.48 * s,
        12,
        [0.94, 0.76, 0.34],
        Finish::Metal {
            spec_power: 22.0,
            spec_gain: 0.65,
        },
        true,
    );
    // Cedar tree trunk.
    b.add_frustum(
        Vec2::ZERO,
        0.0,
        0.48 * s,
        0.15 * s,
        0.12 * s,
        8,
        [0.36, 0.22, 0.12],
        Finish::Matte,
        true,
    );

    // 5 lush scalloped evergreen pine bough tiers with delicate snow-frosted tips.
    let tiers: [(f32, f32, f32, f32, f32, f32); 5] = [
        (0.32, 1.02, 1.02, 0.74, 0.38, 0.00),
        (0.76, 1.48, 0.86, 0.62, 0.30, 0.26),
        (1.20, 1.88, 0.70, 0.50, 0.22, 0.52),
        (1.62, 2.24, 0.52, 0.37, 0.13, 0.78),
        (2.00, 2.62, 0.34, 0.24, 0.00, 1.05),
    ];
    let pine_dark = [0.042, 0.225, 0.122];
    let pine_tip = [0.075, 0.335, 0.180];
    let snow_frost = [0.88, 0.94, 0.99];
    for (yb, yt, or, ir, tr, rot) in tiers {
        b.add_pine_tier(
            yb * s,
            yt * s,
            or * s,
            ir * s,
            tr * s,
            rot,
            10,
            pine_dark,
            pine_tip,
            snow_frost,
        );
    }

    // Colorful glossy 3D Christmas ornaments + warm fairy-light anchor list.
    let ornament_palette: [[f32; 3]; 4] = [
        [0.95, 0.16, 0.22], // ruby red
        [0.99, 0.80, 0.30], // burnished gold
        [0.86, 0.94, 1.00], // frost silver
        [0.96, 0.38, 0.18], // warm holiday tangerine-red
    ];
    let mut fairy_lights = Vec::new();
    for (tier_i, (yb, yt, or, _, _, rot)) in tiers.iter().enumerate() {
        let count = 6usize.saturating_sub(tier_i).max(3);
        let y_orn = (yb + (yt - yb) * 0.22) * s;
        let r_orn = or * 0.90 * s;
        for k in 0..count {
            #[expect(clippy::cast_precision_loss)]
            let a = rot + TAU * k as f32 / count as f32 + 0.15;
            let col = ornament_palette[(tier_i + k) % ornament_palette.len()];
            b.add_bauble(
                Vec3::new(a.cos() * r_orn, y_orn, a.sin() * r_orn),
                0.088 * s,
                col,
                Finish::Crystal,
            );
            // Companion warm fairy light nestled slightly above & between ornaments.
            let la = a + PI / count as f32;
            let lr = or * 0.84 * s;
            let ly = (yb + (yt - yb) * 0.48) * s;
            let light_col = if (tier_i + k).is_multiple_of(3) {
                [1.00, 0.44, 0.28]
            } else {
                [1.00, 0.86, 0.44]
            };
            fairy_lights.push((Vec3::new(la.cos() * lr, ly, la.sin() * lr), light_col));
        }
    }

    // Wrapped festive gift boxes nestled around the snowy tree base!
    let gifts = [
        GiftSpec {
            pos: Vec2::new(0.48, 0.32),
            half_xz: Vec2::new(0.16, 0.16),
            height: 0.24,
            yaw: 0.35,
            box_col: [0.84, 0.14, 0.20],
            rib_col: [0.98, 0.82, 0.36],
        },
        GiftSpec {
            pos: Vec2::new(-0.46, 0.34),
            half_xz: Vec2::new(0.15, 0.13),
            height: 0.20,
            yaw: -0.45,
            box_col: [0.94, 0.74, 0.28],
            rib_col: [0.84, 0.14, 0.20],
        },
        GiftSpec {
            pos: Vec2::new(0.12, 0.56),
            half_xz: Vec2::new(0.14, 0.14),
            height: 0.18,
            yaw: 0.18,
            box_col: [0.14, 0.46, 0.32],
            rib_col: [0.98, 0.82, 0.36],
        },
        GiftSpec {
            pos: Vec2::new(-0.18, 0.54),
            half_xz: Vec2::new(0.13, 0.15),
            height: 0.22,
            yaw: -0.22,
            box_col: [0.84, 0.14, 0.20],
            rib_col: [0.92, 0.96, 1.00],
        },
    ];
    let gift_count = if finale { 4 } else { 2 };
    for gift in gifts.into_iter().take(gift_count) {
        let p = gift.pos * s;
        let hz = gift.half_xz * s;
        let y0 = -0.58;
        let y1 = y0 + gift.height * s;
        b.add_tapered_box(p, y0, y1, hz, 1.0, gift.yaw, gift.box_col, Finish::Matte);
        // Satin cross ribbon strips on top & sides.
        b.add_tapered_box(
            p,
            y0,
            y1 + 0.012,
            Vec2::new(hz.x * 1.03, hz.y * 0.22),
            1.0,
            gift.yaw,
            gift.rib_col,
            Finish::Emissive,
        );
        b.add_tapered_box(
            p,
            y0,
            y1 + 0.012,
            Vec2::new(hz.x * 0.22, hz.y * 1.03),
            1.0,
            gift.yaw,
            gift.rib_col,
            Finish::Emissive,
        );
    }

    // Glowing golden 3D 5-point Christmas Star Topper!
    let star_y = 2.74 * s;
    b.add_upright_star(
        Vec3::new(0.0, star_y, 0.0),
        0.25 * s,
        0.105 * s,
        0.048 * s,
        [1.00, 0.88, 0.42],
        Finish::Emissive,
    );

    (b.build(), fairy_lights, star_y)
}

#[allow(clippy::too_many_lines)]
fn spawn_advent_deco(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    glow_image: &Handle<Image>,
    span: Vec2,
    door: u8,
    roots: &mut Vec<Entity>,
) {
    let finale = door >= 24;
    let opaque_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        ..default()
    });
    let glow_quad = meshes.add(Rectangle::new(1.0, 1.0));
    let flame_mesh = meshes.add(build_candle_flame_mesh());

    // 1. 4 Corner Candle Clusters + 2 Midfield Rail Candle Clusters.
    let corner_candle_mesh = meshes.add(build_candle_cluster_mesh(&CORNER_CANDLES));
    for (idx, (anchor, yaw)) in corner_rail_anchors(span).into_iter().enumerate() {
        let root = spawn_candle_cluster(
            commands,
            materials,
            &corner_candle_mesh,
            &flame_mesh,
            &glow_quad,
            &opaque_mat,
            glow_image,
            &CORNER_CANDLES,
            anchor,
            yaw,
            idx,
            finale,
        );
        roots.push(root);
    }

    let mid_candle_mesh = meshes.add(build_candle_cluster_mesh(&MIDFIELD_CANDLES));
    for (idx, (anchor, yaw)) in midfield_rail_anchors(span).into_iter().enumerate() {
        let root = spawn_candle_cluster(
            commands,
            materials,
            &mid_candle_mesh,
            &flame_mesh,
            &glow_quad,
            &opaque_mat,
            glow_image,
            &MIDFIELD_CANDLES,
            anchor,
            yaw,
            idx + 4,
            finale,
        );
        roots.push(root);
    }

    // 2. 4 Lush Decorated 3D Christmas Trees flanking the outer left & right corners!
    let (tall_mesh_raw, tall_lights, tall_star_y) = build_christmas_tree_mesh(true, finale);
    let (short_mesh_raw, short_lights, short_star_y) = build_christmas_tree_mesh(false, finale);
    let tall_mesh = meshes.add(tall_mesh_raw);
    let short_mesh = meshes.add(short_mesh_raw);

    for (idx, (anchor, yaw, tall)) in advent_tree_anchors(span).into_iter().enumerate() {
        let (mesh_handle, lights, star_y) = if tall {
            (&tall_mesh, &tall_lights, tall_star_y)
        } else {
            (&short_mesh, &short_lights, short_star_y)
        };
        let root = commands
            .spawn((
                DuelStage,
                TableDeco,
                Pickable::IGNORE,
                Mesh3d(mesh_handle.clone()),
                MeshMaterial3d(opaque_mat.clone()),
                Transform::from_translation(to_world(anchor, TABLE_Y))
                    .with_rotation(Quat::from_rotation_y(yaw)),
            ))
            .id();
        roots.push(root);

        // Glowing golden star-topper additive halo.
        let star_alpha = if finale { 0.85 } else { 0.70 };
        let star_scale = if tall { 1.15 } else { 0.96 };
        let star_mat = materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.88, 0.44, star_alpha),
            base_color_texture: Some(glow_image.clone()),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            depth_bias: sort_bias(0.05),
            ..default()
        });
        #[expect(clippy::cast_precision_loss)]
        let star_phase = idx as f32 * 1.3;
        let star_halo = commands
            .spawn((
                DuelStage,
                TableDeco,
                Pickable::IGNORE,
                Mesh3d(glow_quad.clone()),
                MeshMaterial3d(star_mat),
                Transform::from_xyz(0.0, star_y, 0.04)
                    .with_rotation(Quat::from_rotation_x(-0.62))
                    .with_scale(Vec3::splat(star_scale)),
                DecoGlow {
                    phase: star_phase,
                    speed: 1.9,
                    min_alpha: star_alpha * 0.65,
                    max_alpha: star_alpha,
                    rgb: [1.0, 0.88, 0.44],
                    base_scale: Vec3::splat(star_scale),
                },
            ))
            .id();
        commands.entity(root).add_child(star_halo);

        // Gently twinkling fairy lights spiralling around the pine boughs!
        for (li, (pos, rgb)) in lights.iter().enumerate() {
            let max_a = if finale { 0.88 } else { 0.76 };
            let light_mat = materials.add(StandardMaterial {
                base_color: Color::srgba(rgb[0], rgb[1], rgb[2], max_a),
                base_color_texture: Some(glow_image.clone()),
                alpha_mode: AlphaMode::Add,
                unlit: true,
                depth_bias: sort_bias(0.05),
                ..default()
            });
            #[expect(clippy::cast_precision_loss)]
            let phase = idx as f32 * 2.3 + li as f32 * 0.97;
            let bulb = commands
                .spawn((
                    DuelStage,
                    TableDeco,
                    Pickable::IGNORE,
                    Mesh3d(glow_quad.clone()),
                    MeshMaterial3d(light_mat),
                    Transform::from_translation(*pos)
                        .with_rotation(Quat::from_rotation_x(-0.68))
                        .with_scale(Vec3::splat(0.24)),
                    DecoGlow {
                        phase,
                        speed: 2.2 + ((li % 4) as f32) * 0.45,
                        min_alpha: 0.22,
                        max_alpha: max_a,
                        rgb: *rgb,
                        base_scale: Vec3::splat(0.24),
                    },
                ))
                .id();
            commands.entity(root).add_child(bulb);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_candle_cluster(
    commands: &mut Commands,
    materials: &mut Assets<StandardMaterial>,
    base_mesh: &Handle<Mesh>,
    flame_mesh: &Handle<Mesh>,
    glow_quad: &Handle<Mesh>,
    opaque_mat: &Handle<StandardMaterial>,
    glow_image: &Handle<Image>,
    specs: &[CandleSpec],
    anchor: Vec2,
    yaw: f32,
    cluster_idx: usize,
    finale: bool,
) -> Entity {
    let root = commands
        .spawn((
            DuelStage,
            TableDeco,
            Pickable::IGNORE,
            Mesh3d(base_mesh.clone()),
            MeshMaterial3d(opaque_mat.clone()),
            Transform::from_translation(to_world(anchor, TABLE_Y))
                .with_rotation(Quat::from_rotation_y(yaw)),
        ))
        .id();

    for (ci, spec) in specs.iter().enumerate() {
        let flame_pos = Vec3::new(spec.off.x, 0.06 + spec.h + 0.055, spec.off.y);
        #[expect(clippy::cast_precision_loss)]
        let phase = cluster_idx as f32 * 1.9 + ci as f32 * 2.3;
        let flame_scale = Vec3::splat(0.92 + (spec.h * 0.22));
        let flame = commands
            .spawn((
                DuelStage,
                TableDeco,
                Pickable::IGNORE,
                Mesh3d(flame_mesh.clone()),
                MeshMaterial3d(opaque_mat.clone()),
                Transform::from_translation(flame_pos).with_scale(flame_scale),
                DecoFlame {
                    phase,
                    base_pos: flame_pos,
                    base_scale: flame_scale,
                },
            ))
            .id();
        commands.entity(root).add_child(flame);

        // Soft warm additive candlelight halo around each flame!
        let halo_alpha = if finale { 0.68 } else { 0.58 };
        let halo_size = 0.68 + spec.h * 0.25;
        let halo_mat = materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.66, 0.22, halo_alpha),
            base_color_texture: Some(glow_image.clone()),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            depth_bias: sort_bias(0.05),
            ..default()
        });
        let halo = commands
            .spawn((
                DuelStage,
                TableDeco,
                Pickable::IGNORE,
                Mesh3d(glow_quad.clone()),
                MeshMaterial3d(halo_mat),
                Transform::from_translation(flame_pos + Vec3::Y * 0.07)
                    .with_rotation(Quat::from_rotation_x(-0.85))
                    .with_scale(Vec3::splat(halo_size)),
                DecoGlow {
                    phase,
                    speed: 4.8 + (ci as f32) * 0.9,
                    min_alpha: halo_alpha * 0.72,
                    max_alpha: halo_alpha,
                    rgb: [1.0, 0.66, 0.22],
                    base_scale: Vec3::splat(halo_size),
                },
            ))
            .id();
        commands.entity(root).add_child(halo);
    }

    root
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::layout::{Seat, TableLayout};
    use baylee_client_core::test_support::ViewBuilder;
    use baylee_core::ids::PlayerId;

    fn test_app(seats: u8, theme: TableTheme) -> App {
        let view = ViewBuilder::new(seats).build();
        let mut duel = Duel::default();
        duel.receive_view(view);
        crate::rebuild_board(&mut duel);
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<crate::prefs::Prefs>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<TableDecoState>()
            .insert_resource(ActiveTableTheme(theme))
            .insert_resource(duel)
            .add_systems(Update, (sync_table_deco, animate_table_deco).chain());
        app
    }

    #[test]
    fn adventure_landmarks_stay_on_the_rails_and_leave_with_the_duel() {
        use crate::feltmat::Landscape;
        for (seats, place) in [
            (2, Landscape::Town),
            (4, Landscape::Forest),
            (8, Landscape::Vault),
        ] {
            let mut app = test_app(seats, TableTheme::Adventure(place));
            app.update();
            let state = app.world().resource::<TableDecoState>();
            assert_eq!(state.roots.len(), 6);
            let previous = state.roots.clone();
            for root in &previous {
                let entity = app.world().entity(*root);
                assert!(entity.contains::<DuelStage>());
                assert!(!entity.get::<Pickable>().unwrap().should_block_lower);
                let material = entity.get::<MeshMaterial3d<StandardMaterial>>().unwrap();
                assert!(
                    app.world()
                        .resource::<Assets<StandardMaterial>>()
                        .get(&material.0)
                        .unwrap()
                        .unlit
                );
            }
            app.update();
            assert_eq!(app.world().resource::<TableDecoState>().roots, previous);
            app.world_mut().resource_mut::<ActiveTableTheme>().0 = TableTheme::Standard;
            app.update();
            assert!(
                app.world_mut()
                    .query_filtered::<Entity, With<TableDeco>>()
                    .iter(app.world())
                    .next()
                    .is_none()
            );
        }
    }

    #[test]
    fn standard_theme_spawns_zero_deco_entities() {
        let mut app = test_app(2, TableTheme::Standard);
        app.update();
        let count = app
            .world_mut()
            .query_filtered::<Entity, With<TableDeco>>()
            .iter(app.world())
            .count();
        assert_eq!(count, 0, "Standard table must remain 100% untouched");
    }

    #[test]
    fn ranked_tiers_paper_through_champion_spawn_and_escalate_in_splendor() {
        let mut heights = Vec::new();
        let mut verts = Vec::new();
        for tier in 0u8..=10 {
            let mesh = build_ranked_corner_mesh(tier);
            let pos = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .and_then(bevy::mesh::VertexAttributeValues::as_float3)
                .expect("vertex positions");
            let max_y = pos.iter().map(|p| p[1]).fold(0.0_f32, f32::max);
            heights.push(max_y);
            verts.push(pos.len());

            // Verify spawning in ECS succeeds with Pickable::IGNORE and DuelStage.
            let mut app = test_app(2, TableTheme::Ranked { tier });
            app.update();
            let roots = app.world().resource::<TableDecoState>().roots.len();
            assert!(
                roots >= 4,
                "Ranked tier {tier} (including Paper=0) must spawn 3D table decorations"
            );
            for (pickable, stage) in app
                .world_mut()
                .query_filtered::<(&Pickable, &DuelStage), With<TableDeco>>()
                .iter(app.world())
            {
                assert_eq!(*pickable, Pickable::IGNORE);
                let _ = stage;
            }
        }
        // Strictly escalating physical prominence from Paper (0) up to Champion (10).
        assert!(heights[0] < heights[1], "Wood > Paper");
        assert!(heights[1] < heights[2], "Iron > Wood");
        assert!(heights[2] < heights[3], "Bronze > Iron");
        assert!(heights[3] < heights[4], "Silver > Bronze");
        assert!(heights[4] < heights[5], "Gold > Silver");
        assert!(heights[5] < heights[6], "Platinum > Gold");
        assert!(heights[6] < heights[7], "Diamond > Platinum");
        assert!(heights[7] < heights[8], "Master > Diamond");
        assert!(heights[8] < heights[9], "Grandmaster > Master");
        assert!(heights[9] < heights[10], "Champion > Grandmaster");
        assert!(
            verts[10] > verts[0] * 4,
            "Champion mesh should be dramatically richer than Paper ({} vs {})",
            verts[10],
            verts[0]
        );
    }

    #[test]
    fn advent_theme_spawns_candles_flames_trees_and_cleans_up_on_switch_to_standard() {
        let mut app = test_app(2, TableTheme::Advent { door: 24 });
        app.update();
        let deco_count = app
            .world_mut()
            .query_filtered::<Entity, With<TableDeco>>()
            .iter(app.world())
            .count();
        let flame_count = app
            .world_mut()
            .query_filtered::<Entity, With<DecoFlame>>()
            .iter(app.world())
            .count();
        let glow_count = app
            .world_mut()
            .query_filtered::<Entity, With<DecoGlow>>()
            .iter(app.world())
            .count();
        // 4 corner clusters * 3 candles + 2 midfield clusters * 2 candles = 16 animated flames!
        assert_eq!(flame_count, 16);
        // 16 candle halos + 4 tree star halos + fairy lights!
        assert!(
            glow_count >= 50,
            "expected candle + star + fairy glows, got {glow_count}"
        );
        assert!(deco_count >= 70);

        // Switching back to Standard despawns all 3D props cleanly.
        app.world_mut().resource_mut::<ActiveTableTheme>().0 = TableTheme::Standard;
        app.update();
        let remaining = app
            .world_mut()
            .query_filtered::<Entity, With<TableDeco>>()
            .iter(app.world())
            .count();
        assert_eq!(remaining, 0);
    }

    #[test]
    fn all_deco_anchors_stay_outside_every_seat_playmat_across_2p_to_8p() {
        for seats in [2u8, 3, 4, 6, 8] {
            let roster: Vec<Seat> = (0..seats).map(|i| Seat::alone(PlayerId::new(i))).collect();
            let layout = TableLayout::seated(&roster, 16.0 / 9.0, None);
            let (min, max) = layout.extent().expect("extent");
            let reach = min.abs().max(max.abs());
            let span = (reach + Vec2::splat(SLAB_MARGIN)) * 2.0;

            let anchors: Vec<Vec2> = corner_rail_anchors(span)
                .into_iter()
                .map(|(p, _)| p)
                .chain(midfield_rail_anchors(span).into_iter().map(|(p, _)| p))
                .chain(advent_tree_anchors(span).into_iter().map(|(p, _, _)| p))
                .collect();

            for anchor in anchors {
                // Must sit strictly outside the play area bounding box `[-reach, reach]`.
                let outside_extent =
                    anchor.x.abs() > reach.x + 0.5 || anchor.y.abs() > reach.y + 0.5;
                assert!(
                    outside_extent,
                    "anchor {anchor:?} encroached on playmat extent {reach:?} at {seats}P"
                );
                // And far from the central dial (`radius > 2.5`).
                assert!(
                    anchor.length() > 2.5,
                    "anchor {anchor:?} encroached on central dial at {seats}P"
                );
            }
        }
    }
}
