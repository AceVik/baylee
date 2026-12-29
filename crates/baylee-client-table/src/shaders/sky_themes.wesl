// What a themed table puts behind itself, over the sky of the hour.
//
// The arenas of the ranked ladder, the landscapes of an Adventure and the
// winter night of Advent. A module of its own, and imported only by the
// pipeline of a themed table (`THEMED`, `sky.rs`): the sky every other game
// is played under is compiled without a line of it.
//
// Everything sparse in here (a spark, a flake, a window) is placed by
// `noise.wesl`'s integer lattice, one candidate a cell.

import baylee_client_table::shaders::noise::{hash2, hash_cell};

const TAU: f32 = 6.2831855;

/// The sky of `theme` (`TableTheme::to_uniform`), over the hour's own.
fn themed(
    sky: vec3<f32>,
    uv: vec2<f32>,
    p: vec2<f32>,
    aspect: f32,
    theme: vec4<f32>,
    day: f32,
    budget: f32,
    t: f32,
) -> vec3<f32> {
    if (theme.x > 2.5) {
        return adventure_sky(sky, p, aspect, theme.z, t, day, budget);
    }
    if (theme.x > 1.5) {
        return ranked_sky(sky, uv, p, theme.z, day, t);
    }
    if (theme.x > 0.5 && theme.y > 0.001) {
        return advent_winter_sky(sky, uv, p, aspect, theme.z, clamp(theme.y, 0.0, 1.0), t);
    }
    return sky;
}

/// Landscapes in the visible wedges beside and above the table. These
/// silhouettes use height-relative units, independent of the seat count.
/// The same sky clock and reduced motion setting still drive the scene.
fn adventure_sky(
    sky: vec3<f32>, p: vec2<f32>, aspect: f32, region: f32, t: f32, dawn: f32, budget: f32,
) -> vec3<f32> {
    let rim = min(p.x, aspect - p.x);
    if (region > 1.5) {
        // Ribbed arches, recessed piers and a thin band of amethyst light
        // behind them. Keep the distinction between rules day and night.
        let bay = abs(fract((rim + 0.035) * 4.7) - 0.5);
        let curve = 0.035 + 0.235 * (0.25 * bay + 1.96 * bay * bay);
        let edge = min((0.39 - bay) * 0.213, p.y - curve);
        let opening = smoothstep(0.0, 0.003, edge);
        let ridge = 1.0 - smoothstep(0.001, 0.004, abs(edge + 0.009));
        let blockwork = abs(fract(p.y * 22.0) - 0.5);
        let stone = vec3<f32>(0.12, 0.11, 0.18) * (0.65 + 0.40 * dawn + 0.35 * blockwork)
            + vec3<f32>(0.31, 0.24, 0.40) * ridge;
        let mist = vec3<f32>(0.29, 0.18, 0.47) * (0.58 + dawn * 0.52)
            + vec3<f32>(0.26, 0.41, 0.64) * exp(-edge * edge * 455.0) * 0.52;
        return mix(stone, sky * 0.27 + mist, opening);
    }
    if (region < 0.5) {
        // Cross-gabled slate roofs and little warm mullioned windows.
        let lane = p.x * 10.2;
        let lot = hash_cell(vec2<i32>(i32(floor(lane)), 37));
        let u = abs(fract(lane) - 0.5);
        let top = 0.039 + lot * 0.117;
        let roof = smoothstep(-0.002, 0.002, p.y - top - u * 0.138);
        let wall = smoothstep(0.060, 0.066, p.y - top);
        let dusk = mix(sky, vec3<f32>(0.84, 0.50, 0.24), 0.16 + 0.18 * dawn);
        var house = mix(vec3<f32>(0.11, 0.136, 0.188), vec3<f32>(0.245, 0.162, 0.132), wall)
            * (0.66 + 0.34 * dawn + 0.29 * lot);
        let panes = abs(fract(vec2<f32>(u * 4.0, (p.y - top) * 21.0)) - 0.5);
        let window = 1.0 - smoothstep(0.19, 0.24, max(panes.x, panes.y * 0.76));
        house += vec3<f32>(0.75, 0.42, 0.18) * window * wall * (0.64 + lot * 0.26);
        return mix(dusk, house, max(roof, wall));
    }
    // Two rows of firs with staggered branches and golden forest motes.
    var wood = mix(sky, vec3<f32>(0.15, 0.38, 0.33), 0.28);
    for (var layer = 0; layer < 2; layer += 1) {
        let depth = f32(layer);
        let cell = p.x * (19.0 - 8.0 * depth) + 7.42 * depth;
        let seed = hash_cell(vec2<i32>(i32(floor(cell)), 55 + layer));
        let height = p.y - 0.026 - seed * 0.091 - depth * 0.051;
        let branch = fract(height * (35.0 - depth * 14.0));
        let ext = max(0.0, height) * (5.0 - 2.1 * depth) * (0.52 + branch * 0.48);
        let silhouette = smoothstep(-0.018, 0.018, ext - abs(fract(cell) - 0.5)) * step(0.0, height);
        let bark = mix(vec3<f32>(0.12, 0.25, 0.24), vec3<f32>(0.029, 0.115, 0.103), depth);
        wood = mix(wood, bark * (0.58 + 0.53 * dawn + seed * 0.18), silhouette * (0.70 + 0.30 * depth));
    }
    let pollen = p * 35.0 + vec2<f32>(sin(t * 0.3) * 0.22, t * 0.16);
    let speck = 1.0 - smoothstep(0.019, 0.094, length(fract(pollen) - 0.5));
    return wood + vec3<f32>(0.86, 0.76, 0.29) * speck * step(0.923, hash2(floor(pollen))) * budget;
}

fn ranked_sky_tint(tier: f32) -> vec3<f32> {
    let idx = clamp(i32(floor(tier + 0.5)), 0, 11);
    if (idx == 0) { return vec3<f32>(0.78, 0.70, 0.56); }
    if (idx == 1) { return vec3<f32>(0.76, 0.50, 0.28); }
    if (idx == 2) { return vec3<f32>(0.58, 0.68, 0.76); }
    if (idx == 3) { return vec3<f32>(0.80, 0.52, 0.34); }
    if (idx == 4) { return vec3<f32>(0.72, 0.84, 0.94); }
    if (idx == 5) { return vec3<f32>(0.96, 0.74, 0.30); }
    if (idx == 6) { return vec3<f32>(0.44, 0.90, 0.82); }
    if (idx == 7) { return vec3<f32>(0.40, 0.78, 1.00); }
    if (idx == 8) { return vec3<f32>(0.78, 0.48, 0.98); }
    if (idx == 9) { return vec3<f32>(0.96, 0.32, 0.42); }
    if (idx == 10) { return vec3<f32>(1.00, 0.86, 0.52); }
    return vec3<f32>(0.64, 0.68, 0.74);
}

fn ranked_sky_secondary(tier: f32) -> vec3<f32> {
    let idx = clamp(i32(floor(tier + 0.5)), 0, 11);
    if (idx == 6) { return vec3<f32>(0.80, 0.94, 0.92); }
    if (idx == 7) { return vec3<f32>(0.74, 0.92, 1.00); }
    if (idx == 8) { return vec3<f32>(0.96, 0.74, 0.42); }
    if (idx == 9) { return vec3<f32>(1.00, 0.72, 0.36); }
    if (idx == 10) { return vec3<f32>(0.90, 0.96, 1.00); }
    return ranked_sky_tint(tier);
}

/// Escalating Ranked arena atmosphere behind the table corners & flanks:
/// subtle atmospheric tint for Paper/Wood/Iron -> gleaming metallic aura for
/// Bronze/Silver/Gold/Platinum -> dramatic prism/arcane/imperial shimmer &
/// floating motes for Diamond/Master/Grandmaster/Champion.
fn ranked_sky(base: vec3<f32>, uv: vec2<f32>, p: vec2<f32>, tier: f32, day: f32, t: f32) -> vec3<f32> {
    let idx = clamp(i32(floor(tier + 0.5)), 0, 11);
    let tint = ranked_sky_tint(tier);
    let accent = ranked_sky_secondary(tier);
    let corner = smoothstep(0.28, 0.92, length((uv - 0.5) * vec2<f32>(1.28, 1.05)));
    let day_scale = mix(1.0, select(0.55, 0.78, idx >= 7 && idx != 11), day);

    // Base intensity climbs steadily from Paper (0) to Champion (10); Unranked (11) stays quiet.
    var strength = 0.032;
    if (idx == 1) { strength = 0.044; }
    if (idx == 2) { strength = 0.056; }
    if (idx == 3) { strength = 0.075; }
    if (idx == 4) { strength = 0.095; }
    if (idx == 5) { strength = 0.135; }
    if (idx == 6) { strength = 0.165; }
    if (idx == 7) { strength = 0.210; }
    if (idx == 8) { strength = 0.250; }
    if (idx == 9) { strength = 0.300; }
    if (idx == 10) { strength = 0.360; }
    if (idx == 11) { strength = 0.040; }

    let wave = 0.5 + 0.5 * sin(uv.x * 5.0 - uv.y * 3.0 + t * 0.24);
    var col = base + tint * (strength * (0.72 + 0.28 * wave)) * corner * day_scale;
    if (idx >= 5 && idx != 11) {
        let grade_w = select(0.14, select(0.24, 0.34, idx >= 9), idx >= 7) * corner * mix(0.65, 0.50, day);
        col = mix(col, mix(col, tint * 0.85, 0.65), grade_w);
    }

    // Sweeping prestige arena aurora ribbons for Gold (5) .. Champion (10).
    if (idx >= 5 && idx != 11) {
        let rib_w = select(0.14, select(0.24, 0.34, idx >= 9), idx >= 7);
        let ribbon_y = p.y + 0.052 * sin(p.x * 4.2 + t * 0.18) + 0.024 * cos(p.x * 10.0 - t * 0.22);
        let band_a = exp(-pow((ribbon_y - 0.22) * 11.0, 2.0));
        let band_b = exp(-pow((ribbon_y - 0.74) * 9.5, 2.0));
        let shimmer = 0.62 + 0.38 * sin(p.x * 24.0 - t * 0.42);
        let rib_col = mix(tint, accent, smoothstep(0.15, 0.85, uv.x));
        col += rib_col * (band_a * 0.85 + band_b * 0.55) * shimmer * rib_w * corner * day_scale;
    }

    // Subtle rising celestial/arcane/prism arena sparks for Diamond (7) .. Champion (10).
    if (idx >= 7 && idx != 11) {
        let mote_uv = p * 26.0 + vec2<f32>(sin(t * 0.22 + p.y * 3.0) * 0.25, t * 0.32);
        let mc = vec2<i32>(floor(mote_uv));
        let ms = hash_cell(mc + vec2<i32>(41, 73));
        let thresh = select(0.84, 0.78, idx >= 9);
        if (ms > thresh) {
            let mpos = vec2<f32>(
                hash_cell(mc + vec2<i32>(11, 59)),
                hash_cell(mc + vec2<i32>(83, 17)),
            );
            let d = distance(fract(mote_uv), mpos);
            let spark = 1.0 - smoothstep(0.015, 0.11, d);
            let pulse = 0.45 + 0.55 * sin(t * (1.8 + ms * 2.0) + ms * TAU);
            let mcol = mix(tint, accent, step(0.91, ms));
            col += mcol * spark * pulse * select(0.32, 0.50, idx >= 9) * corner * day_scale;
        }
    }

    // Dramatic diagonal sovereign light shafts on Grandmaster (9) / Champion (10).
    if (idx == 9 || idx == 10) {
        let ray_l = pow(max(0.0, cos((p.x * 3.8 + p.y * 2.2) - t * 0.12)), 6.0);
        let ray_r = pow(max(0.0, cos((p.x * 3.8 - p.y * 2.2) + t * 0.10)), 6.0);
        let rays = (ray_l + ray_r) * 0.5 * corner * smoothstep(0.95, 0.15, uv.y);
        col += mix(tint, accent, 0.45) * rays * select(0.11, 0.16, idx == 10) * day_scale;
    }

    return col;
}

/// Cozy snowy starry Christmas winter night sky behind the Advent table:
/// deep sapphire-midnight sky, subtle winter aurora, snow-dusted ridges,
/// warm golden cottage/hearth horizon bokeh, twinkling Christmas star, and
/// three gentle falling snow layers (integer `hash_cell` lattice only).
fn advent_winter_sky(
    base: vec3<f32>,
    uv: vec2<f32>,
    p: vec2<f32>,
    aspect: f32,
    door: f32,
    advent: f32,
    t: f32,
) -> vec3<f32> {
    let finale = smoothstep(18.0, 24.0, door);
    // Deep crisp winter-night sapphire gradient (replaces cool slate with starry Christmas night).
    let night_top = vec3<f32>(0.020, 0.036, 0.088);
    let night_low = vec3<f32>(0.052, 0.072, 0.135);
    let winter_grad = mix(night_top, night_low, smoothstep(0.0, 1.0, uv.y));
    var sky = mix(base, max(base, winter_grad), 0.58 * advent);

    // Delicate winter northern aurora (frost-emerald & champagne-gold ribbons, never muddy).
    let wave = p.y + 0.048 * sin(p.x * 3.6 + t * 0.11) + 0.020 * cos(p.x * 8.8 - t * 0.14);
    let ribbon_a = exp(-pow((wave - 0.18) * 11.5, 2.0));
    let shimmer = 0.65 + 0.35 * sin(p.x * 24.0 + t * 0.22);
    let aurora_col = mix(vec3<f32>(0.10, 0.36, 0.34), vec3<f32>(0.88, 0.66, 0.28), smoothstep(0.15, 0.85, uv.x));
    sky += aurora_col * ribbon_a * shimmer * (0.28 + 0.08 * finale) * advent;

    // Warm golden cottage/hearth glow along the lower snowy horizon & outer sides.
    let side_open = smoothstep(0.24, 0.52, abs(uv.x - 0.5));
    let hearth_band = smoothstep(0.42, 0.98, uv.y);
    sky += vec3<f32>(0.68, 0.34, 0.10) * hearth_band * (0.18 + 0.22 * side_open) * advent;

    // Cozy soft warm golden cottage-window / holiday-light bokeh orbs along the visible outer flanks & horizon.
    let bokeh_uv = p * 8.2;
    let bc = vec2<i32>(floor(bokeh_uv));
    let bs = hash_cell(bc + vec2<i32>(31, 67));
    if (bs > 0.56 && (uv.y > 0.16 || side_open > 0.3)) {
        let bpos = vec2<f32>(
            0.2 + 0.6 * hash_cell(bc + vec2<i32>(19, 43)),
            0.2 + 0.6 * hash_cell(bc + vec2<i32>(59, 23)),
        );
        let bd = distance(fract(bokeh_uv), bpos);
        let b_rad = mix(0.15, 0.32, hash_cell(bc + vec2<i32>(71, 13)));
        let orb = 1.0 - smoothstep(b_rad * 0.20, b_rad, bd);
        let warm_pulse = 0.74 + 0.26 * sin(t * (1.1 + bs * 1.4) + bs * TAU);
        let orb_col = mix(
            vec3<f32>(1.00, 0.76, 0.32),
            vec3<f32>(0.96, 0.34, 0.24),
            step(0.86, bs),
        );
        let flank_fade = smoothstep(0.12, 0.58, uv.y) * (0.45 + 0.55 * side_open);
        sky += orb_col * orb * warm_pulse * flank_fade * (0.36 + 0.10 * finale) * advent;
    }

    // Crisp twinkling Christmas star (4-point starflare) in the visible upper-left winter sky.
    let xmas_star = vec2<f32>(0.082 * aspect, 0.105);
    let sd = p - xmas_star;
    let sr = length(sd);
    let star_core = exp(-sr * 52.0);
    let cross_h = exp(-abs(sd.y) * 210.0) * exp(-abs(sd.x) * 18.0);
    let cross_v = exp(-abs(sd.x) * 210.0) * exp(-abs(sd.y) * 18.0);
    let star_twinkle = 0.84 + 0.16 * sin(t * 2.1);
    sky += vec3<f32>(1.00, 0.93, 0.72) * (star_core * 0.72 + (cross_h + cross_v) * 0.42)
        * star_twinkle * (0.78 + 0.28 * finale) * advent;

    // Three depth layers of gentle falling winter snow (integer `hash_cell` lattice).
    // Layer 1: foreground soft drifting snowflakes.
    let fall1 = p * 16.0 + vec2<f32>(sin(t * 0.32 + p.y * 3.5) * 0.38 - t * 0.16, -t * 0.58);
    let c1 = vec2<i32>(floor(fall1));
    let s1 = hash_cell(c1 + vec2<i32>(13, 29));
    if (s1 > 0.76) {
        let off1 = vec2<f32>(hash_cell(c1 + vec2<i32>(7, 41)), hash_cell(c1 + vec2<i32>(53, 19)));
        let d1 = distance(fract(fall1), off1);
        let flake1 = 1.0 - smoothstep(0.025, 0.135, d1);
        sky += vec3<f32>(0.94, 0.97, 1.00) * flake1 * 0.62 * advent;
    }
    // Layer 2: mid-distance snow & occasional golden starlight flakes.
    let fall2 = p * 32.0 + vec2<f32>(cos(t * 0.26 + p.y * 4.8) * 0.28 - t * 0.10, -t * 0.36);
    let c2 = vec2<i32>(floor(fall2));
    let s2 = hash_cell(c2 + vec2<i32>(71, 89));
    if (s2 > 0.77) {
        let off2 = vec2<f32>(hash_cell(c2 + vec2<i32>(37, 11)), hash_cell(c2 + vec2<i32>(23, 67)));
        let d2 = distance(fract(fall2), off2);
        let flake2 = 1.0 - smoothstep(0.020, 0.13, d2);
        let tint2 = mix(vec3<f32>(0.90, 0.95, 1.00), vec3<f32>(1.00, 0.88, 0.54), step(0.92, s2));
        sky += tint2 * flake2 * 0.44 * advent;
    }
    // Layer 3: fine distant crisp winter snowdust.
    let fall3 = p * 58.0 + vec2<f32>(sin(t * 0.18 + p.y * 6.0) * 0.18 - t * 0.06, -t * 0.22);
    let c3 = vec2<i32>(floor(fall3));
    let s3 = hash_cell(c3 + vec2<i32>(97, 47));
    if (s3 > 0.81) {
        let off3 = vec2<f32>(hash_cell(c3 + vec2<i32>(61, 31)), hash_cell(c3 + vec2<i32>(29, 83)));
        let d3 = distance(fract(fall3), off3);
        let flake3 = 1.0 - smoothstep(0.02, 0.14, d3);
        sky += vec3<f32>(0.86, 0.93, 1.00) * flake3 * 0.28 * advent;
    }

    return sky;
}
