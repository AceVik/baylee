// What is behind the table: a clouded sky by day, stars and a crescent moon
// by night, and a warm band across both at dawn and dusk.
//
// Ornament, and therefore arithmetic. `docs/legal.md` §2 is the reason there
// is no photograph here, and it is also the cheap answer: one pass over a
// quad, no texture to load, no bytes in the wasm bundle and nothing to fail
// to fetch in a browser.
//
// # Why it is drawn in screen space
//
// The quad is a child of the camera and covers the frustum, and everything
// below works from the **framebuffer** position rather than the mesh's uv.
// That is what makes the sky hold still when the player orbits: a sky mapped
// onto geometry would swing past, and at this camera — about fourteen degrees
// off vertical — a sky mapped onto anything *in* the world would be under the
// table rather than behind it.
//
// So the sun and the moon are placed on the screen, in the two upper corners.
// That is not a compromise, it is the only place they can be seen: the table
// is cut as a racetrack precisely so that the corners of the window are not
// felt, and the corners are therefore the whole of the visible sky at the
// shot a duel opens on.
//
// # WebGL2
//
// Uniforms only, no storage buffers, every loop bound at compile time. The
// star field counts to a literal.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{globals, view};
import baylee_client_table::shaders::noise::{hash2, hash_cell, vnoise};

struct SkyParams {
    /// 0 is full night, 1 is full day. `baylee_client_core::sky::phase`.
    day: f32,
    /// 0 at noon and at midnight, 1 in the middle of a dawn or a dusk.
    glow: f32,
    /// The clock everything moves on: 1 normally, 0 for reduce-motion.
    motion: f32,
    /// Atmosphere density budget (`0.0`..=`1.0`).
    budget: f32,
    /// Shared table theme uniform (`ActiveTableTheme` / `TableTheme::to_uniform`).
    theme: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: SkyParams;

const TAU: f32 = 6.2831855;

// The day sky, display-referred like every colour this project writes down.
const DAY_HIGH: vec3<f32> = vec3<f32>(0.19, 0.34, 0.49);
const DAY_LOW: vec3<f32> = vec3<f32>(0.91, 0.73, 0.48);
const CLOUD_LIT: vec3<f32> = vec3<f32>(1.00, 0.90, 0.68);
const CLOUD_SHADE: vec3<f32> = vec3<f32>(0.40, 0.46, 0.55);
const SUN_CORE: vec3<f32> = vec3<f32>(1.000, 0.976, 0.855);

// Blue-black air matches the mineral table and the hand's dark ground.
// The grade lives behind those surfaces: it never touches the card art.
const NIGHT_HIGH: vec3<f32> = vec3<f32>(0.022, 0.031, 0.050);
const NIGHT_LOW: vec3<f32> = vec3<f32>(0.065, 0.094, 0.112);
const MOON_CORE: vec3<f32> = vec3<f32>(0.973, 0.965, 0.902);
const STAR_TINT: vec3<f32> = vec3<f32>(0.898, 0.925, 1.000);

/// The low sun. Only ever multiplied by `params.glow`, so a pinned sky never
/// sees it.
const DUSK_WARM: vec3<f32> = vec3<f32>(0.976, 0.510, 0.278);

/// Where the sun and the moon stand, in aspect-corrected screen space with
/// the origin at the top left.
///
/// Opposite upper corners so that neither is ever behind the table, and so
/// that a dusk has both of them in frame at once — which is the one moment
/// this sky has that neither of its ends does.
const SUN_AT: vec2<f32> = vec2<f32>(0.064, 0.082);
const MOON_AT: vec2<f32> = vec2<f32>(-0.060, 0.080);

// Small, because the wedge is small. Measured off a screenshot rather than
// chosen: the sky the player actually sees at the opening shot is about a
// tenth of the window high in each corner, so a body wider than that is a
// body half of which is behind the table.
const SUN_R: f32 = 0.025;
const MOON_R: f32 = 0.027;
/// How far the shadow disc is pushed off the moon to leave a crescent.
const MOON_BITE: vec2<f32> = vec2<f32>(0.017, -0.011);

/// How fast the cloud deck drifts, in screen widths per second.
///
/// Raised from 0.0065, where it was chosen so that a player reading a card
/// never caught it moving — and succeeded so completely that the owner asked
/// for clouds that move. A screen width every forty seconds is the compromise:
/// look at the sky and it is going somewhere, look at a card and the sky is
/// not what you notice. The two decks and the sun's rim are all scaled off
/// this, so the deck, its veil and the lit edges stay in step.
const DRIFT: f32 = 0.020;
/// How fast a star finishes one twinkle.
const TWINKLE: f32 = 1.7;

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    let lo = c / 12.92;
    return select(lo, hi, c > vec3<f32>(0.04045));
}

/// Three octaves, normalised back to 0..1. One more than the table's cloth
/// gets: a cloud is read at the size of the whole window and wants the
/// coarse end, and the fine end is what stops the edges reading as blobs.
fn fbm(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var amplitude = 0.5;
    var total = 0.0;
    var at = p;
    for (var i = 0; i < 5; i = i + 1) {
        sum = sum + amplitude * vnoise(at);
        total = total + amplitude;
        at = at * 2.07;
        amplitude = amplitude * 0.5;
    }
    return sum / total;
}

/// A round glow that falls off fast enough to be a light and not a wash.
fn halo(d: f32, radius: f32, reach: f32) -> f32 {
    let t = clamp(1.0 - (d - radius) / reach, 0.0, 1.0);
    return t * t * t;
}

// Landscapes in the visible wedges beside and above the table. These
// silhouettes use height-relative units, independent of the seat count.
// The same sky clock and reduced motion setting still drive the scene.
fn adventure_sky(
    sky: vec3<f32>, p: vec2<f32>, aspect: f32, region: f32, t: f32,
) -> vec3<f32> {
    let rim = min(p.x, aspect - p.x);
    let dawn = params.day;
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
    return wood + vec3<f32>(0.86, 0.76, 0.29) * speck * step(0.923, hash2(floor(pollen))) * params.budget;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Framebuffer position over the viewport's size: screen space, whatever
    // the quad is and however the camera is pointed. The **main pass's**
    // viewport, `(x, y, w, h)`: it is the one this fragment is drawn in, and
    // smaller than `view.viewport` where a phone draws the table at an inner
    // resolution of its own (`MainPassResolutionOverride`).
    let size = max(view.main_pass_viewport.zw, vec2<f32>(1.0, 1.0));
    let uv = (in.position.xy - view.main_pass_viewport.xy) / size;
    let aspect = size.x / size.y;
    // Aspect-corrected, and measured from whichever side the body is on so
    // that the sun and the moon keep their distance from *their* corner on a
    // window of any shape. A negative x in the constant means the right edge.
    let p = vec2<f32>(uv.x * aspect, uv.y);
    let sun = vec2<f32>(select(SUN_AT.x, aspect + SUN_AT.x, SUN_AT.x < 0.0), SUN_AT.y + (1.0 - params.day) * 0.28);
    let moon = vec2<f32>(select(MOON_AT.x, aspect + MOON_AT.x, MOON_AT.x < 0.0), MOON_AT.y + params.day * 0.24);

    let t = globals.time * params.motion;

    // Golden-hour daylight: honey highlights above cool slate cloud shadows.
    // ---- day ----------------------------------------------------------
    var lit = mix(DAY_HIGH, DAY_LOW, smoothstep(0.0, 1.0, uv.y));

    if params.day > 0.001 {
    // Two decks, the upper one thinner and faster, so the sky has a depth to
    // it rather than one sheet of noise sliding past.
    let deck = fbm(p * 4.8 + vec2<f32>(t * DRIFT, t * DRIFT * 0.30));
    let veil = fbm(p * 9.1 + vec2<f32>(t * DRIFT * 2.1, -t * DRIFT * 0.4) + 21.7);
    // Shaped hard: `smoothstep` on the field is what turns noise into cloud
    // with sky between it, and a linear field is the flat grey overcast that
    // every first attempt at this produces.
    let body = smoothstep(0.38, 0.67, deck * 0.75 + veil * 0.25);
    // The rim: cloud is brightest on the side the sun is on, and the cheap
    // way to say so without a gradient is to sample the field again a little
    // way towards the sun and take the difference.
    let towards = normalize(sun - p + vec2<f32>(1e-4));
    let ahead = smoothstep(
        0.46,
        0.72,
        fbm((p + towards * 0.035) * 4.8 + vec2<f32>(t * DRIFT, t * DRIFT * 0.30))
    );
    let rim = clamp(body - ahead, 0.0, 1.0);
    let cloud = mix(CLOUD_SHADE, CLOUD_LIT, clamp(0.36 + body * 0.38 + veil * 0.25 + rim * 3.5, 0.0, 1.0));
    lit = mix(lit, cloud, body);

    // The sun: a hard core, a corona, and a wide bloom that the cloud in
    // front of it is allowed to sit on top of.
    let ds = distance(p, sun);
    let disc = 1.0 - smoothstep(SUN_R * 0.92, SUN_R, ds);
    // Measured off a screenshot and pulled in twice: the first draft reached
    // 0.55 of the screen at 0.30 and washed out the tab strip in the corner
    // it stands in. A sun is allowed to be the brightest thing on screen and
    // is not allowed to make the interface in front of it unreadable.
    let corona = halo(ds, SUN_R, 0.13) * 0.60 + halo(ds, SUN_R, 0.38) * 0.24;
    lit += SUN_CORE * corona * 0.45 * (1.0 - body * 0.65);
    lit = mix(lit, SUN_CORE, disc * (1.0 - body * 0.45));

    let ray_angle = atan2(p.y - sun.y, p.x - sun.x);
    let rays = pow(max(0.0, sin(ray_angle * 11.0 + 0.08 * sin(t * 0.12))), 8.0);
    lit += SUN_CORE * rays * halo(ds, SUN_R, 0.38) * 0.032
        * smoothstep(SUN_R, SUN_R * 2.5, ds) * (1.0 - body);
    }

    // ---- night --------------------------------------------------------
    var dark = mix(NIGHT_HIGH, NIGHT_LOW, smoothstep(0.0, 1.0, uv.y));

    if params.day < 0.999 {
    // A faint band of something further away, so the night is not a flat
    // fill between the stars.
    let deep = fbm(p * 3.3 + vec2<f32>(t * DRIFT * 0.25, 0.0) + 61.3);
    dark += vec3<f32>(0.035, 0.065, 0.075) * smoothstep(0.42, 0.82, deep);

    // Stars: one candidate per cell of a grid, kept or dropped by its own
    // hash, so the field is even without being a lattice.
    let cell = p * 46.0;
    let id = floor(cell);
    let seed = hash2(id);
    var star = 0.0;
    if (seed > 0.86) {
        let at = vec2<f32>(hash2(id + 7.1), hash2(id + 19.4));
        let d = distance(fract(cell), at);
        let size = mix(0.055, 0.115, hash2(id + 3.7));
        // Twinkling is a *brightness*, not a size: a star that changed size
        // would crawl, and one that goes out entirely reads as a dead pixel.
        let beat = 0.55 + 0.45 * sin(t * TWINKLE * mix(0.6, 1.6, seed) + seed * TAU);
        star = (1.0 - smoothstep(0.0, size, d)) * beat;
    }
    dark += STAR_TINT * star * 0.55;

    // A second, denser layer of much fainter ones, so the gaps between the
    // bright stars are not a solid colour. It has to be *discs* like the
    // layer above and not a hash of the cell: a per-cell constant paints the
    // whole cell, and the first version of this line put a field of tiny
    // grey squares behind the table.
    let fine = p * 118.0;
    let fid = floor(fine);
    let fseed = hash2(fid + 91.7);
    if (fseed > 0.90) {
        let at = vec2<f32>(hash2(fid + 5.3), hash2(fid + 23.9));
        let d = distance(fract(fine), at);
        dark += STAR_TINT * (1.0 - smoothstep(0.0, 0.14, d)) * 0.12;
    }

    // The moon: a disc with a second disc taken out of it, and a glow that
    // belongs to the whole body rather than to the crescent — the dark limb
    // of a real crescent moon is still lit by the sky around it.
    let dm = distance(p, moon);
    let full = 1.0 - smoothstep(MOON_R * 0.94, MOON_R, dm);
    let bite = 1.0 - smoothstep(MOON_R * 0.92, MOON_R * 0.99, distance(p, moon + MOON_BITE));
    let crescent = clamp(full - bite, 0.0, 1.0);
    // A little relief on the lit face, so it is a body and not a sticker.
    var seas = 1.0;
    if dm < MOON_R { seas = 0.88 + 0.12 * vnoise((p - moon) * 180.0); }
    dark += MOON_CORE * (crescent * seas * 0.85 + halo(dm, MOON_R, 0.20) * 0.18);

    // Fine curtains of aurora, visible at the open shoulders of the table.
    let curtain = p.y + 0.065 * sin(p.x * 3.2 + t * 0.08)
        + 0.025 * sin(p.x * 8.0 - t * 0.11);
    let gauze = exp(-pow((curtain - 0.23) * 16.0, 2.0));
    let filaments = 0.65 + 0.35 * sin(p.x * 38.0 + deep * 6.0 + t * 0.15);
    dark += mix(vec3<f32>(0.075, 0.20, 0.17), vec3<f32>(0.11, 0.10, 0.23), uv.x)
        * gauze * filaments * 1.15 * params.budget;
    }

    // Drifting sparks belong to the night sky, not to the lands in play.
    let dust_cell = p * 24.0 + vec2<f32>(t * 0.025, t * 0.045);
    let dust_id = floor(dust_cell);
    let dust_seed = hash2(dust_id + 83.0);
    let dust = 1.0 - smoothstep(0.012, 0.065, length(fract(dust_cell) - 0.5));
    dark += vec3<f32>(0.25, 0.60, 0.68) * dust * step(0.91, dust_seed)
        * (0.55 + 0.45 * sin(t * 0.7 + dust_seed * TAU)) * params.budget;

    // ---- the two of them, and the light between them -------------------
    var sky = mix(dark, lit, params.day);
    // Dawn and dusk: a warm band low in the frame, strongest where the light
    // is coming from. Added rather than mixed, because what it is is light.
    let low = smoothstep(0.15, 1.0, uv.y);
    let side = 1.0 - smoothstep(0.0, aspect * 0.9, distance(p, vec2<f32>(sun.x, 1.0)));
    sky += DUSK_WARM * params.glow * (low * 0.16 + side * 0.14);

    // Distant blue-green mist picks up the inlay's colours. Broad, dim and slow:
    // a room around the table, never a luminous HUD competing with the hand.
    let ribbon = p.y + 0.055 * sin(p.x * 3.4 + t * 0.075)  + 0.025 * sin(p.x * 8.0 - t * 0.09);
    let aurora = exp(-pow((ribbon - 0.72) * 9.0, 2.0));
    let sheen = 0.7 + 0.3 * sin(p.x * 4.0 - t * 0.11);
    var air_colour = mix(vec3<f32>(0.16, 0.22, 0.24), vec3<f32>(0.12, 0.24, 0.20), uv.x);
    air_colour += vec3<f32>(0.14, 0.075, 0.04) * pow(abs(uv.x * 2.0 - 1.0), 3.0);
    sky += air_colour * aurora * sheen * mix(0.32, 0.10, params.day);
    // Hazy mountain ridges ground the sky. Analytic silhouettes keep their
    // detail quiet and cost no texture fetches or additional geometry.
    for (var layer = 0; layer < 3; layer = layer + 1) {
        let z = f32(layer);
        let ridge = 0.79 + z * 0.064
            + 0.046 * sin(p.x * (3.1 + z) + z * 7.0)
            + 0.020 * sin(p.x * (9.0 + z * 2.0) + z * 3.0);
        let silhouette = smoothstep(ridge - 0.002, ridge + 0.002, p.y);
        let distant = mix(vec3<f32>(0.036, 0.065, 0.082), vec3<f32>(0.39, 0.52, 0.54), params.day);
        sky = mix(sky, distant * (1.0 - z * 0.16), silhouette * (0.48 + z * 0.15));
    }
    // Ranked arena sky accent: escalating tier atmosphere behind the racetrack
    // table; Standard (`theme.x <= 0.5`) skips both branches completely.
    if (params.theme.x > 2.5) {
        sky = adventure_sky(sky, p, aspect, params.theme.z, t);
    } else if (params.theme.x > 1.5 && params.theme.x < 2.5) {
        sky = ranked_sky(sky, uv, p, params.theme.z, params.day, globals.time * params.motion);
    } else if (params.theme.x > 0.5 && params.theme.x < 1.5 && params.theme.y > 0.001) {
        sky = advent_winter_sky(sky, uv, p, aspect, params.theme.z, clamp(params.theme.y, 0.0, 1.0), t);
    }

    // Lens-like framing, not a post-process: the table and the artwork keep
    // their own exposure. Both daytime and night retain readable shadows.
    let vignette = smoothstep(0.30, 0.85, length((uv - 0.5) * vec2<f32>(0.85, 1.0)));
    sky *= 1.0 - vignette * mix(0.30, 0.12, params.day);

    return vec4<f32>(to_linear(sky), 1.0);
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

    // Gentle snow-dusted moonlight glint along the distant mountain ridges.
    let ridge_line = 0.79 + 0.046 * sin(p.x * 3.1) + 0.020 * sin(p.x * 9.0);
    let snow_cap = exp(-pow((p.y - ridge_line) * 42.0, 2.0));
    sky += vec3<f32>(0.62, 0.76, 0.92) * snow_cap * 0.22 * advent;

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
