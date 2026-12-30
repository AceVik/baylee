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
    /// The sun's place in window heights from the top left, its strength;
    /// `w` is how much of its light comes from below, as at an evening's end.
    sun: vec4<f32>,
    /// The moon's from the top **right**, its strength; `w` is the mist of a
    /// morning, 0 to 1.
    moon: vec4<f32>,
    /// Shared table theme uniform (`TableTheme::to_uniform`).
    theme: vec4<f32>,
    /// `x` is how many points high the window is: a star has a size in
    /// points, not in pixels, and a small window shows fewer of them.
    glass: vec4<f32>,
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
            // The mist of a morning lies in the valleys, not on the crests.
            let mist = params.moon.w * smoothstep(0.012, 0.085, depth) * (0.40 + 0.11 * far);
            hill = mix(hill, mix(params.horizon.rgb, vec3<f32>(0.93, 0.92, 0.95) * params.middle.b * 1.15, 0.55), mist);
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

/// How far off the cloud deck is where a point of the window looks at it, as
/// a scale: near overhead, five times that at the horizon.
fn reach(y: f32) -> f32 {
    return 1.0 / (max(HORIZON - y, 0.0) + 0.21);
}

/// Where a point of the window lies on the cloud deck, seen from below: a few
/// large clouds overhead, and many small ones towards the horizon.
fn deck(p: vec2<f32>, aspect: f32) -> vec2<f32> {
    let far = reach(p.y);
    return vec2<f32>((p.x - aspect * 0.5) * far, far * 1.05) * 0.30;
}

/// How thick a cloud is there, before the weather cuts it off: the soft
/// field for where, the round heads for what it looks like.
fn heap(noise: vec4<f32>) -> f32 {
    return noise.r * 0.54 + noise.g * 0.46;
}

/// One layer of stars, a candidate in each square of `apart` points, `few` of
/// them kept. A star is a point of light, and a bright one is hardly larger:
/// it is brighter, and one can tell its colour.
fn stars(p: vec2<f32>, apart: f32, few: f32, pixel: f32, t: f32) -> vec3<f32> {
    let cells = params.glass.x / apart;
    let at = p * cells;
    let cell = vec2<i32>(floor(at));
    let kept = hash_cell(cell);
    if (kept > few) { return vec3<f32>(0.0); }
    let one = hash_cell(cell + vec2<i32>(4096, 17));
    let two = hash_cell(cell + vec2<i32>(23, 4096));
    let off = (fract(at) - 0.18 - 0.64 * vec2<f32>(one, two)) / cells;
    // Many faint ones for a bright one, as over any field.
    let bright = 0.20 + 0.92 * pow(1.0 - kept / few, 5.0);
    let wide = max(pixel * 0.74, 0.70 / params.glass.x) * (0.68 + 0.78 * bright);
    let away = dot(off, off) / (wide * wide);
    let point = exp(-away) + 0.10 * bright * exp(-away * 0.16);
    // From blue-white over white to amber.
    let warm = fract(one * 7.0 + two * 3.0);
    let cold = mix(vec3<f32>(0.62, 0.78, 1.00), vec3<f32>(1.00, 0.97, 0.92), smoothstep(0.15, 0.50, warm));
    let tint = mix(cold, vec3<f32>(1.00, 0.74, 0.50), smoothstep(0.62, 0.94, warm));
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
    let band = exp(-abs(p.y - HORIZON) * (5.0 - 2.0 * params.sun.w) - abs(from_sun.x) * (1.2 - 0.5 * params.sun.w))
        * params.glow.w * (1.0 - 0.75 * day);
    let near_sun = bloom * (0.85 * exp(-sun_d * 9.0) + 0.52 * exp(-sun_d * 2.6))
        + params.sun.z * 0.42 * exp(-max(sun_d - SUN_R, 0.0) * 34.0);
    sky = mix(sky, params.glow.rgb, clamp(near_sun + band * 0.55, 0.0, 0.85));

    let from_moon = p - moon;
    let moon_d = length(from_moon);

    if (params.zenith.w > 0.0) {
        // The Milky Way is an arch over the table: its middle is above the
        // window, and its two ends come down through the corners the table
        // leaves open, on the right below the moon.
        let half = aspect * 0.5;
        let u = (p.x - half) / half;
        let slope = 1.02 * u / half;
        let steep = inverseSqrt(1.0 + slope * slope);
        let line = (p.y + 0.13 - 0.51 * u * u) * steep;
        // Dust, in drifts of many sizes: it bends the band, thins it and
        // piles it up, so that no edge of it is a line.
        let dust = field(p * 0.74 + vec2<f32>(0.17, 0.52), pixel * 0.74);
        let across = line + (dust.r - 0.46) * 0.20;
        let river = 0.58 * exp(-across * across * 100.0) + 0.42 * exp(-line * line * 20.0);
        // A dark lane runs along it, torn by the same dust.
        let torn = across + 0.012 + (dust.b - 0.5) * 0.06;
        let lane = exp(-torn * torn * 1500.0) * smoothstep(0.34, 0.60, dust.g);
        let way = river * clamp(1.45 * dust.r - 0.06 + 0.35 * (dust.b - 0.5), 0.10, 1.2) * (1.0 - 0.58 * lane);
        // Stars drown in the haze above the hills and in the moon's light.
        let clear = (1.0 - smoothstep(0.45, 0.92, down)) * (1.0 - 0.7 * exp(-moon_d * 9.0));
        let dark = params.zenith.w * clear;
        sky = sky + mix(vec3<f32>(0.028, 0.042, 0.096), vec3<f32>(0.118, 0.104, 0.146), way) * way * dark;
        // The brightest are out first, while the air is still blue.
        sky = sky + stars(p, 40.0, 0.44, pixel, t) * pow(params.zenith.w, 0.6) * clear;
        // The band is made of stars: there are more of them in it than the
        // light between them can hide.
        sky = sky + stars(p + 7.3, 9.0, min(0.05 + 1.15 * way, 0.80), pixel, t) * dark * (0.34 + 0.40 * way);
        @if(!SIMPLE) {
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
    }

    if (params.moon.z > 0.0) {
        // Light in the air round it, close and wide; then the body.
        let halo = 0.130 * exp(-max(moon_d - MOON_R, 0.0) * 24.0) + 0.026 * exp(-moon_d * 6.0);
        sky = sky + vec3<f32>(0.80, 0.90, 1.00) * halo * params.moon.z;
        if (moon_d < MOON_R + pixel * 2.0) {
            let face = moon_face(from_moon / MOON_R, pixel);
            sky = mix(sky, max(sky, face.rgb), face.a * params.moon.z);
        }
    }

    if (params.sun.z > 0.0 && sun_d < SUN_R + pixel * 2.0) {
        let disc = 1.0 - smoothstep(SUN_R * 0.90 - pixel, SUN_R + pixel, sun_d);
        sky = mix(sky, mix(params.glow.rgb, vec3<f32>(0.97, 0.95, 0.89), 0.40 + 0.50 * day), disc * params.sun.z);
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
    let at = deck(p, aspect);
    // How many tiles a pixel spans here: the deck runs away from the eye.
    let far = reach(p.y);
    let span = pixel * far * far * 0.30;
    // Everything far away takes the colour of the air in front of it.
    let clear = smoothstep(0.0, 0.30, HORIZON - p.y);

    // Which light they stand in, and how sharply: the sun's until it is
    // down, the moon's when it is up, and neither in the blue hour, when a
    // cloud has no bright side.
    let by_sun = params.sun.z >= params.moon.z;
    let light = select(from_moon, from_sun, by_sun);
    let sharp = clamp(abs(params.sun.z - params.moon.z), 0.0, 1.0);
    let close = exp(-length(light) * select(3.2, 1.5, by_sun));

    var out = sky;
    @if(!SIMPLE) {
        // The high deck: long, thin, slow.
        let ice = field(vec2<f32>(at.x * 0.44 + at.y * 0.21, at.y * 1.60 - at.x * 0.30) + vec2<f32>(t * (5.0 / HOUR), 0.3), span * 1.4);
        let wisp = smoothstep(0.46, 0.86, ice.r) * (0.55 + 0.45 * ice.b) * (0.09 + 0.33 * params.middle.w) * clear;
        out = mix(sky, mix(params.shade.rgb, params.lit.rgb, 0.72 + 0.28 * close), wisp);
    }

    // The low deck. Where the weather is, then the heaps in it.
    let drift = vec2<f32>(t * (10.0 / HOUR), t * (2.0 / HOUR));
    let weather = field(at * 0.31 + vec2<f32>(t * (2.0 / HOUR), 0.71), span * 0.31).r;
    // It is fair where the sun and the moon stand: theirs are the corners the
    // table leaves open, and a cloud passes them without staying.
    let fair = 0.15 * exp(-dot(light, light) * 34.0) * sharp;
    let edge = 0.80 - 0.46 * params.horizon.w - (weather - 0.5) * 0.42 + fair;
    let body = heap(field(at + drift, span)) - edge;
    // Its torn edge reaches this far out and no further. What lies beyond is
    // air, and nothing more is read for it.
    let rough = smoothstep(-0.075, 0.045, body);
    if (rough <= 0.0) { return out; }
    // The edge goes at a pace of its own, so no cloud keeps its shape; the
    // nearer the cloud, the less of it is edge.
    let small = field(vec2<f32>(at.x * 3.1 - at.y * 1.0, at.y * 3.1 + at.x * 1.0) + vec2<f32>(t * (23.0 / HOUR), 0.4), span * 3.3);
    var heaped = body + (small.g - 0.52) * mix(0.115, 0.155, smoothstep(1.0, 3.0, far)) * rough;
    @if(!SIMPLE) {
        let tiny = field(at * 8.3 + drift * 9.0 + 0.2, span * 8.3);
        heaped = heaped + (tiny.g - 0.5) * 0.050 * rough;
        if (params.hills.w > 0.5) {
            heaped = heaped + (field(at.yx * 21.0 + drift * 20.0, span * 21.0).g - 0.5) * 0.026 * rough;
        }
    }
    let thick = heaped;
    if (thick <= 0.0) { return out; }

    var bright: f32;
    // Which way a cloud's surface looks: 1 towards the light, -1 away.
    var turned = 0.0;
    @if(SIMPLE) {
        bright = mix(0.42, exp(-thick * 3.4), 0.35 + 0.65 * sharp);
    }
    @else {
        // How much cloud lies between this and its light: two looks that way,
        // and always a little from above, which is what gives it an underside.
        // At the end of an evening the light comes from below instead.
        let toward = normalize(-light + vec2<f32>(1e-4, -0.10 + 0.22 * params.sun.w));
        let one = heap(field(deck(p + toward * 0.020, aspect) + drift, span * 2.0)) - edge;
        let two = heap(field(deck(p + toward * 0.060, aspect) + drift, span * 4.0)) - edge;
        turned = clamp((body - one) * 16.0, -1.0, 1.0) * sharp;
        let behind = max(one, 0.0) * 4.2 + max(two, 0.0) * 4.0 + thick * 1.1;
        // Its heads stand out of it: what rises towards the light is brighter
        // than what falls away behind.
        bright = mix(0.42, exp(-behind), 0.35 + 0.65 * sharp)
            + clamp((heaped - one) * 3.4, -0.26, 0.20) * (0.25 + 0.75 * sharp);
    }
    // Crisp where the light falls on it, and soft on the side turned away.
    let cover = smoothstep(0.0, 0.115 - 0.055 * turned, thick) * mix(0.55, 1.0, clear);
    // A thin edge lets the light through from behind.
    bright = mix(bright, 1.0, (1.0 - cover) * (0.42 + 0.20 * turned));
    let night = select(1.0, 0.20 + 1.25 * close, !by_sun);
    // The light of a low sun reaches the undersides over the horizon.
    let under = params.sun.w * smoothstep(0.25, 0.80, p.y) * 0.34;
    var cloud = mix(mix(params.shade.rgb, params.lit.rgb, under), params.lit.rgb, clamp(bright * night, 0.0, 1.04));
    // A rim: gold where the sun is behind the cloud, silver by the moon.
    let rim = select(vec3<f32>(0.56, 0.66, 0.80) * close, params.glow.rgb * params.glow.w * 0.9, by_sun);
    cloud = cloud + rim * sharp * close * 4.0 * cover * (1.0 - cover) * (0.30 + 0.20 * turned);
    cloud = mix(params.horizon.rgb, cloud, 0.30 + 0.70 * clear);
    return mix(out, cloud, cover);
}
