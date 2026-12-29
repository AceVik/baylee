// What is behind the table: a clouded sky by day, stars and a crescent moon
// by night, and between the two a sunset, a blue hour and a sunrise.
//
// Ornament, and therefore arithmetic. `docs/legal.md` §2 is the reason there
// is no photograph here.
//
// # What it may cost
//
// A background is not worth a tenth of a picture. Three things keep it
// small, and each is worth more than the next:
//
// - it is drawn after the table (`SkyMaterial::alpha_mode`), so a pixel the
//   table covers is never shaded, and most of a window is table;
// - the hills are drawn before what they hide. Under the hand almost every
//   pixel is a hill, and a hill is one fetch;
// - no field is summed here. Every cloud, crest and band is read out of the
//   one picture of noise `tilenoise.rs` painted at start.
//
// What has to be crisp is computed at the window's own resolution: stars,
// the two discs, the crests and the edge of a cloud.
//
// # Why it is drawn in screen space
//
// The quad is a child of the camera and covers the frustum, and everything
// below works from the **framebuffer** position rather than the mesh's uv.
// That is what makes the sky hold still when the player orbits: a sky mapped
// onto geometry would swing past, and at this camera, about fourteen degrees
// off vertical, a sky mapped onto anything *in* the world would be under the
// table rather than behind it.
//
// So the sun and the moon are placed on the screen, in the two upper
// corners. It is the only place they can be seen: the table is cut as a
// racetrack precisely so that the corners of the window are not felt, and
// the corners and the narrow wedges below them are therefore the whole of
// the visible sky at the shot a duel opens on.
//
// # Colours
//
// None is written down here. What an hour looks like is
// `baylee_client_core::sky::palette`, display-referred, and tested there.

import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::{globals, view};
import baylee_client_table::shaders::noise::hash_cell;
@if(THEMED) import baylee_client_table::shaders::sky_themes::themed;

struct SkyParams {
    /// The air overhead; `w` is how much of the stars is out.
    zenith: vec4<f32>,
    /// The air half way down; `w` is the daylight, 0 to 1.
    middle: vec4<f32>,
    /// The air over the hills; `w` is how much the low clouds cover.
    horizon: vec4<f32>,
    /// A cloud in the light; `w` is the atmosphere preference, 0 to 1.
    lit: vec4<f32>,
    /// A cloud's underside; `w` is the clock everything moves on: 1
    /// normally, 0 for a still picture.
    shade: vec4<f32>,
    /// The light round the sun, `w` its strength.
    glow: vec4<f32>,
    /// The nearest hills; `w` is 1 for the full detail, 0 for the lighter.
    hills: vec4<f32>,
    /// The sun's place in window heights from the top left, its strength.
    sun: vec4<f32>,
    /// The moon's from the top **right**, its strength.
    moon: vec4<f32>,
    /// Shared table theme uniform (`TableTheme::to_uniform`).
    theme: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> params: SkyParams;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var tile: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var tile_sampler: sampler;

const TAU: f32 = 6.2831855;

/// The two bodies' radii in window heights. Neither may reach the head of
/// the game menu below its corner.
const SUN_R: f32 = 0.026;
const MOON_R: f32 = 0.027;

/// Where the land meets the air, in window heights.
const HORIZON: f32 = 0.86;

/// One turn of the renderer's clock, which starts again after an hour.
/// Every drift goes a whole number of tiles in it, so nothing jumps then.
const HOUR: f32 = 3600.0;

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    let lo = c / 12.92;
    return select(lo, hi, c > vec3<f32>(0.04045));
}

/// The painted noise at `uv`, on the level that suits a pixel `span` tiles
/// wide.
fn field(uv: vec2<f32>, span: f32) -> vec4<f32> {
    return textureSampleLevel(tile, tile_sampler, uv, log2(max(span * 512.0, 1.0)));
}

/// The hills, front to back: `rgb` what they show, `a` how much of the pixel
/// they take. Haze lies between them, so each one is nearer to the air.
fn land(p: vec2<f32>, aspect: f32, pixel: f32) -> vec4<f32> {
    // Above the highest crest there is no question to ask.
    if (p.y < 0.70) { return vec4<f32>(0.0); }
    var seen = vec4<f32>(0.0);
    // The light the sun throws into the haze below it.
    let away = abs(p.x - params.sun.x);
    let lift = params.glow.rgb * params.glow.w * params.sun.z * 0.45 * exp(-away * 1.6);
    for (var row = 0; row < 4; row = row + 1) {
        let far = f32(row);
        // Nearer hills are drawn larger: their line is read more slowly.
        let across = 0.155 + far * 0.050;
        let line = field(vec2<f32>(p.x * across + 0.137 + far * 0.31, 0.11 + far * 0.23), pixel * across);
        let crest = 0.944 - far * 0.052 - (line.r - 0.45) * (0.150 - far * 0.014)
            - (line.b - 0.5) * 0.007 * (1.0 - far * 0.25);
        let cover = smoothstep(-pixel, pixel, p.y - crest);
        if (cover > 0.0) {
            let depth = max(p.y - crest, 0.0);
            // Haze settles in the valley in front of a hill's foot.
            let haze = clamp(0.10 + far * 0.235 + smoothstep(0.0, 0.13, depth) * 0.20, 0.0, 1.0);
            var hill = mix(params.hills.rgb, params.horizon.rgb * 0.92, haze);
            hill = hill + lift * haze;
            @if(THEMED) {
                // Snow on the crests of an Advent night.
                let snow = step(abs(params.theme.x - 1.0), 0.5) * params.theme.y;
                hill = hill + vec3<f32>(0.62, 0.76, 0.92) * 0.20 * snow * exp(-depth * 42.0);
            }
            seen = seen + vec4<f32>(hill, 1.0) * cover * (1.0 - seen.a);
        }
        if (seen.a > 0.996) { break; }
    }
    return seen;
}

/// Where a point of the window lies on the cloud deck, seen from below: wide
/// overhead, and closer together the nearer it is to the horizon.
fn deck(p: vec2<f32>, aspect: f32) -> vec2<f32> {
    let far = 1.0 / (max(HORIZON - p.y, 0.0) + 0.30);
    return vec2<f32>((p.x - aspect * 0.5) * far, far * 1.15) * 0.42;
}

/// How thick a cloud is there, before the weather cuts it off: the soft
/// field for where, the round heads for what it looks like.
fn heap(noise: vec4<f32>) -> f32 {
    return noise.r * 0.54 + noise.g * 0.46;
}

/// One layer of stars, a candidate in each of `cells` to a window's height,
/// `few` of them kept. A star is a point of light: a pixel or two wide on
/// any screen, brighter and not larger when it is a bright one.
fn stars(p: vec2<f32>, cells: f32, few: f32, pixel: f32, t: f32) -> vec3<f32> {
    let at = p * cells;
    let cell = vec2<i32>(floor(at));
    let kept = hash_cell(cell);
    if (kept > few) { return vec3<f32>(0.0); }
    let one = hash_cell(cell + vec2<i32>(4096, 17));
    let two = hash_cell(cell + vec2<i32>(23, 4096));
    let off = (fract(at) - 0.18 - 0.64 * vec2<f32>(one, two)) / cells;
    // Many faint ones for a bright one, as over any field.
    let rank = kept / few;
    let bright = 0.24 + 0.86 * pow(1.0 - rank, 6.0);
    let wide = max(pixel, 0.00080) * (0.68 + 0.70 * bright);
    let point = exp(-dot(off, off) / (wide * wide));
    // Blue-white to a pale gold; the air stirs the light of the bright ones.
    let warm = fract(one * 7.0 + two * 3.0);
    let tint = mix(vec3<f32>(0.72, 0.84, 1.00), vec3<f32>(1.00, 0.90, 0.74), warm * warm);
    let stir = 1.0 - 0.10 * bright * (0.5 + 0.5 * sin(t * TAU * (0.09 + floor(one * 12.0) / HOUR) + two * TAU));
    return tint * point * bright * stir;
}

/// The moon's face at `off` radii from its middle: a ball lit from one side,
/// with its seas, and the light of the earth on the rest of it. `a` is how
/// much of the pixel is moon.
fn moon_face(off: vec2<f32>, pixel: f32) -> vec4<f32> {
    let d = length(off);
    let edge = pixel / MOON_R;
    let inside = 1.0 - smoothstep(1.0 - edge, 1.0 + edge, d);
    if (inside <= 0.0) { return vec4<f32>(0.0); }
    let ball = vec3<f32>(off, sqrt(max(1.0 - d * d, 0.0)));
    let sunward = dot(ball, vec3<f32>(-0.80, 0.42, -0.42));
    let light = smoothstep(-0.02, 0.16, sunward) * (0.80 + 0.20 * smoothstep(0.0, 0.7, sunward));
    let ground = field(off * 0.052 + 0.31, pixel / MOON_R * 0.052);
    let seas = 1.0 - 0.34 * smoothstep(0.42, 0.66, ground.r) - 0.10 * ground.b;
    let face = vec3<f32>(1.00, 0.975, 0.905) * light * seas + vec3<f32>(0.085, 0.115, 0.165) * seas;
    return vec4<f32>(face, inside);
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
    let pixel = 1.0 / size.y;
    // In window heights, so that a circle is one on a window of any shape.
    let p = vec2<f32>(uv.x * aspect, uv.y);
    let t = globals.time * params.shade.w;

    let hills = land(p, aspect, pixel);
    var sky = vec3<f32>(0.0);
    if (hills.a < 0.996) { sky = air(p, aspect, pixel, t); }
    sky = mix(sky, hills.rgb / max(hills.a, 0.004), hills.a);
    @if(THEMED) {
        sky = themed(sky, uv, p, aspect, params.theme, params.middle.w, params.lit.w, t);
    }

    // Half a step of a byte of grain, standing still: without it a sky this
    // smooth is drawn in stripes, and at night they are the brightest thing
    // in it. Before `to_linear`, because the byte it is rounded to is a
    // display one.
    let grain = fract(52.9829189 * fract(dot(floor(in.position.xy), vec2<f32>(0.06711056, 0.00583715)))) - 0.5;
    return vec4<f32>(to_linear(clamp(sky + grain / 255.0, vec3<f32>(0.0), vec3<f32>(1.0))), 1.0);
}

/// Everything above the hills.
fn air(p: vec2<f32>, aspect: f32, pixel: f32, t: f32) -> vec3<f32> {
    let day = params.middle.w;
    let fine = params.hills.w;
    let budget = params.lit.w;
    let sun = params.sun.xy;
    let moon = vec2<f32>(aspect - params.moon.x, params.moon.y);

    // Overhead to the horizon, and the light of a low sun along it.
    let down = clamp(p.y / HORIZON, 0.0, 1.0);
    var sky = mix(params.zenith.rgb, params.middle.rgb, smoothstep(0.0, 0.66, down));
    sky = mix(sky, params.horizon.rgb, pow(smoothstep(0.36, 1.0, down), 1.35));
    let from_sun = p - sun;
    let sun_d = length(from_sun);
    let bloom = params.glow.w * params.sun.z;
    let band = exp(-abs(p.y - HORIZON) * 5.0 - abs(from_sun.x) * 1.2) * params.glow.w * (1.0 - 0.75 * day);
    let near_sun = bloom * (0.85 * exp(-sun_d * 9.0) + 0.52 * exp(-sun_d * 2.6));
    sky = mix(sky, params.glow.rgb, clamp(near_sun + band * 0.55, 0.0, 0.85));

    let from_moon = p - moon;
    let moon_d = length(from_moon);

    if (params.zenith.w > 0.0) {
        // The Milky Way stands up the left side, over the wedge the table
        // leaves open there, away from the moon.
        let across = (p.x - 0.150 - (0.40 - p.y) * 0.42) * 0.922;
        let along = p.y + p.x * 0.42;
        let river = exp(-across * across * 30.0);
        let dust = field(vec2<f32>(across * 0.56, along * 0.40) + 0.17, pixel * 0.6);
        let lane = field(vec2<f32>(across * 0.92 + dust.r * 0.10, along * 0.44) + 0.61, pixel);
        let way = river * (0.25 + 0.85 * dust.r) * (1.0 - 0.62 * smoothstep(0.44, 0.80, lane.r) * river);
        // Stars drown in the haze above the hills and in the moon's light.
        let clear = params.zenith.w * (1.0 - smoothstep(0.45, 0.92, down)) * (1.0 - 0.7 * exp(-moon_d * 9.0));
        sky = sky + mix(vec3<f32>(0.076, 0.112, 0.182), vec3<f32>(0.200, 0.196, 0.205), river * way)
            * way * clear;
        sky = sky + stars(p, 24.0, 0.46, pixel, t) * clear;
        sky = sky + stars(p + 7.3, 70.0, 0.18 + 0.62 * way, pixel, t) * clear * 0.46;
        // A breath of aurora, low in the north.
        if (budget > 0.0) {
            let sway = field(vec2<f32>(p.x * 0.13 + t * (4.0 / HOUR), 0.37), 0.0).r - 0.5;
            let foot = 0.50 + sway * 0.36;
            let rise = foot - p.y;
            if (rise > -0.03 && rise < 0.42) {
                let rays = field(vec2<f32>(p.x * 0.85 + sway * 0.4 - t * (9.0 / HOUR), 0.83), pixel).r;
                let veil = smoothstep(-0.03, 0.03, rise) * exp(-max(rise, 0.0) * 9.0) * (0.35 + 0.9 * rays);
                sky = sky + mix(vec3<f32>(0.030, 0.120, 0.098), vec3<f32>(0.062, 0.050, 0.130), smoothstep(0.02, 0.24, rise))
                    * veil * params.zenith.w * budget;
            }
        }
    }

    if (params.moon.z > 0.0) {
        // Light in the air round it, close and wide; then the body.
        let halo = 0.150 * exp(-max(moon_d - MOON_R, 0.0) * 22.0) + 0.070 * exp(-moon_d * 5.0);
        sky = sky + vec3<f32>(0.80, 0.90, 1.00) * halo * params.moon.z;
        if (moon_d < MOON_R + pixel * 2.0) {
            let face = moon_face(from_moon / MOON_R, pixel);
            sky = mix(sky, max(sky, face.rgb), face.a * params.moon.z);
        }
    }

    if (params.sun.z > 0.0 && sun_d < SUN_R + pixel * 2.0) {
        let disc = 1.0 - smoothstep(SUN_R - pixel * 1.5, SUN_R + pixel, sun_d);
        sky = mix(sky, mix(params.glow.rgb, vec3<f32>(1.0, 0.99, 0.95), 0.45 + 0.45 * day), disc * params.sun.z);
    }

    return clouds(sky, p, aspect, pixel, t, from_sun, from_moon);
}

/// Two decks of cloud over `sky`: thin high ice, and heaps below it.
fn clouds(
    sky: vec3<f32>,
    p: vec2<f32>,
    aspect: f32,
    pixel: f32,
    t: f32,
    from_sun: vec2<f32>,
    from_moon: vec2<f32>,
) -> vec3<f32> {
    let fine = params.hills.w;
    let at = deck(p, aspect);
    // How many tiles a pixel spans here: the deck runs away from the eye.
    let far = 1.0 / (max(HORIZON - p.y, 0.0) + 0.30);
    let span = pixel * far * far * 0.42;
    // Everything far away takes the colour of the air in front of it.
    let clear = smoothstep(0.0, 0.30, HORIZON - p.y);

    // Which light they stand in, and how sharply: the sun's until it is
    // down, the moon's when it is up, and neither in the blue hour, when a
    // cloud has no bright side.
    let by_sun = params.sun.z >= params.moon.z;
    let light = select(from_moon, from_sun, by_sun);
    let sharp = clamp(abs(params.sun.z - params.moon.z), 0.0, 1.0);
    let close = exp(-length(light) * select(3.2, 1.5, by_sun));

    // The high deck: long, thin, slow.
    let ice = field(vec2<f32>(at.x * 0.34 + at.y * 0.16, at.y * 1.15 - at.x * 0.22) + vec2<f32>(t * (5.0 / HOUR), 0.3), span);
    let wisp = smoothstep(0.46, 0.86, ice.r) * (0.55 + 0.45 * ice.b) * (0.16 + 0.26 * params.middle.w) * clear;
    var out = mix(sky, mix(params.shade.rgb, params.lit.rgb, 0.72 + 0.28 * close), wisp);

    // The low deck. Where the weather is, then the heaps in it.
    let drift = vec2<f32>(t * (14.0 / HOUR), t * (3.0 / HOUR));
    let weather = field(at * 0.23 + vec2<f32>(t * (2.0 / HOUR), 0.71), span * 0.23).r;
    let edge = 0.80 - 0.46 * params.horizon.w - (weather - 0.5) * 0.42;
    let body = field(at + drift, span);
    // Their fine edge goes at a pace of its own, so no cloud keeps its shape.
    let small = field(vec2<f32>(at.x * 2.9 - at.y * 0.9, at.y * 2.9 + at.x * 0.9) + vec2<f32>(t * (31.0 / HOUR), 0.4), span * 3.0);
    let tiny = field(at * 7.7 + drift * 9.0 + 0.2, span * 7.7);
    var heaped = heap(body) + (small.g - 0.5) * 0.15 + (tiny.g - 0.5) * 0.055;
    if (fine > 0.5) {
        heaped = heaped + (field(at.yx * 19.0 + drift * 21.0, span * 19.0).g - 0.5) * 0.026;
    }
    let thick = heaped - edge;
    if (thick <= 0.0) { return out; }
    let cover = smoothstep(0.0, 0.085, thick) * mix(0.55, 1.0, clear);

    // How much cloud lies between this and its light: two looks that way,
    // and always a little from above, which is what gives it an underside.
    let toward = normalize(-light + vec2<f32>(1e-4, -0.10));
    let one = heap(field(deck(p + toward * 0.018, aspect) + drift, span * 2.0)) - edge;
    let two = heap(field(deck(p + toward * 0.055, aspect) + drift, span * 4.0)) - edge;
    let behind = max(one, 0.0) * 2.9 + max(two, 0.0) * 3.0 + max(thick, 0.0) * 0.6;
    let through = exp(-behind);
    var bright = mix(0.42, through, 0.35 + 0.65 * sharp);
    // Its heads stand out of it: what rises towards the light is brighter
    // than what falls away behind.
    bright = bright + clamp((thick - one) * 2.6, -0.24, 0.24) * (0.25 + 0.75 * sharp);
    // A thin edge lets the light through from behind.
    bright = mix(bright, 1.0, (1.0 - cover) * 0.55);
    let night = select(1.0, 0.20 + 1.25 * close, !by_sun);
    var cloud = mix(params.shade.rgb, params.lit.rgb, clamp(bright * night, 0.0, 1.15));
    cloud = cloud + params.glow.rgb * params.glow.w * sharp * close * cover * (1.0 - cover) * select(0.35, 0.9, by_sun);
    cloud = mix(params.horizon.rgb, cloud, 0.30 + 0.70 * clear);
    return mix(out, cloud, cover);
}
