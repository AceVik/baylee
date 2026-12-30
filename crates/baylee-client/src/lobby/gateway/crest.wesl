// A gateway's crest: a shield of enamel in a rim of metal, with a charge laid
// on it, or Baylee's own mark in a round one. Which of each is
// `baylee_client_core::lobby::gateway_crest`'s, and the numbers are its places.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct CrestParams {
    // The shield, the field, the charge, and whether it is Baylee's mark.
    shape: vec4<f32>,
    // The field's two tinctures and the metal, in linear light.
    low: vec4<f32>,
    high: vec4<f32>,
    metal: vec4<f32>,
    // How grey it is and how much of it is there.
    how: vec4<f32>,
}

@group(1) @binding(0) var<uniform> params: CrestParams;
@group(1) @binding(1) var picture: texture_2d<f32>;
@group(1) @binding(2) var picture_sampler: sampler;

const PI: f32 = 3.14159265;
// Half the quad, in the shield's own measure: the rest is room for its shadow.
const HALF: f32 = 1.10;
// Where the light stands from here.
const LIGHT: vec2<f32> = vec2<f32>(-0.55, -0.83);

fn is(value: f32, place: f32) -> bool { return abs(value - place) < 0.5; }
fn fill(d: f32, aa: f32) -> f32 { return 1.0 - smoothstep(-aa, aa, d); }
fn block(p: vec2<f32>, half: vec2<f32>) -> f32 {
    let q = abs(p) - half;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0);
}
// A triangle standing on its base.
fn peak(p: vec2<f32>, top: f32, foot: f32, half: f32) -> f32 {
    let slope = normalize(vec2<f32>(foot - top, half));
    return max(dot(vec2<f32>(abs(p.x), top - p.y), slope), p.y - foot);
}
fn star(at: vec2<f32>, r: f32, points: f32, deep: f32) -> f32 {
    let an = PI / points; let en = PI / deep;
    let acs = vec2<f32>(cos(an), sin(an)); let ecs = vec2<f32>(cos(en), sin(en));
    let turn = atan2(at.x, -at.y) + PI * 4.0;
    let bn = turn - 2.0 * an * floor(turn / (2.0 * an)) - an;
    var p = length(at) * vec2<f32>(cos(bn), abs(sin(bn))) - r * acs;
    p = p + ecs * clamp(-dot(p, ecs), 0.0, r * acs.y / ecs.y);
    return length(p) * sign(p.x);
}

// How far a place is from the shield's edge; inside is less than nothing.
fn shield(p: vec2<f32>) -> f32 {
    if params.shape.w > 0.5 || is(params.shape.x, 1.0) {
        return length(p) - 0.93;
    }
    let x = abs(p.x);
    // Two arcs that meet at the foot, upright where they leave the shoulders.
    let foot = length(vec2<f32>(x + 0.1517, max(p.y, 0.0))) - 0.9917;
    // A straight top, or one that dips between two ears.
    let top = select(-p.y - 0.88, -p.y - 0.74 - 0.17 * x * x / 0.7056, is(params.shape.x, 2.0));
    return max(foot, top);
}

// Where the second tincture is: more than nothing inside it.
fn parted(p: vec2<f32>) -> f32 {
    let x = abs(p.x);
    let kind = params.shape.y;
    if is(kind, 0.0) { return -p.y - 0.36; }
    if is(kind, 1.0) { return p.x; }
    if is(kind, 2.0) { return p.y; }
    if is(kind, 3.0) { return (p.x + p.y) * 0.707; }
    if is(kind, 4.0) { return sign(p.x * p.y) * min(x, abs(p.y)); }
    if is(kind, 5.0) { return 0.21 - abs(p.y - x * 0.9 + 0.02) * 0.743; }
    if is(kind, 6.0) { return 0.27 - abs(p.x - p.y) * 0.707; }
    if is(kind, 7.0) { return 0.31 - x; }
    return (x - abs(p.y)) * 0.707;
}

// How far a place is from the charge.
fn charge(p: vec2<f32>) -> f32 {
    let x = abs(p.x);
    let kind = params.shape.z;
    if is(kind, 0.0) { return star(p, 0.54, 5.0, 2.7); }
    if is(kind, 1.0) { return max(star(p, 0.54, 8.0, 3.2), 0.13 - length(p)); }
    if is(kind, 2.0) { return max(length(p) - 0.48, 0.38 - length(p - vec2<f32>(0.19, -0.10))); }
    if is(kind, 3.0) { // a tower with its battlements and its gate
        let walls = min(block(p - vec2<f32>(0.0, 0.14), vec2<f32>(0.25, 0.36)), block(p - vec2<f32>(0.0, -0.32), vec2<f32>(0.35, 0.15)));
        let teeth = block(vec2<f32>(x - 0.135, p.y + 0.44), vec2<f32>(0.065, 0.13));
        let gate = min(block(p - vec2<f32>(0.0, 0.38), vec2<f32>(0.10, 0.16)), length(p - vec2<f32>(0.0, 0.22)) - 0.10);
        return max(walls, -min(teeth, gate));
    }
    if is(kind, 4.0) { // a fir
        let boughs = min(peak(p, -0.56, -0.10, 0.24), min(peak(p, -0.32, 0.14, 0.33), peak(p, -0.06, 0.38, 0.42)));
        return min(boughs, block(p - vec2<f32>(0.0, 0.45), vec2<f32>(0.07, 0.10)));
    }
    if is(kind, 5.0) { // three waves
        let y = p.y - 0.075 * sin(p.x * 9.5);
        let wave = abs(y - 0.31 * clamp(round(y / 0.31), -1.0, 1.0)) - 0.075;
        return max(wave * 0.85, x - 0.50);
    }
    if is(kind, 6.0) { // a cut stone
        let d = (x / 0.40 + abs(p.y) / 0.56 - 1.0) * 0.325;
        return max(d, 0.035 - abs(d + 0.13));
    }
    if is(kind, 7.0) { return min(abs(length(p) - 0.38) - 0.10, length(p) - 0.13); }
    if is(kind, 8.0) { // a flame
        let up = clamp((p.y + 0.58) / 0.76, 0.0, 1.0);
        let bent = p.x - 0.12 * sin((p.y + 0.55) * 5.2) * (1.0 - up);
        let body = select(length(vec2<f32>(bent, p.y - 0.18)) - 0.33, (abs(bent) - 0.33 * up * sqrt(up)) * 0.86, p.y < 0.18);
        let heart = length(vec2<f32>(p.x * 1.25, p.y - 0.28)) - 0.13;
        return max(max(body, -p.y - 0.58), -heart);
    }
    if is(kind, 9.0) { // two mountains
        let high = peak(p - vec2<f32>(-0.13, 0.0), -0.46, 0.38, 0.42);
        let low = peak(p - vec2<f32>(0.27, 0.0), -0.14, 0.38, 0.29);
        let snow = abs(p.y + 0.12 - 0.07 * abs(fract(p.x * 4.0) - 0.5)) - 0.030;
        return max(min(high, low), -max(snow, p.x - 0.12));
    }
    if is(kind, 10.0) { // a sun
        let turn = atan2(p.y, p.x) * 12.0 / (2.0 * PI);
        let ray = (abs(fract(turn) - 0.5) - 0.26) * length(p) * 0.5236;
        return min(length(p) - 0.25, max(ray, max(length(p) - 0.54, 0.33 - length(p))));
    }
    // a crown
    let points = -0.36 + 0.74 * abs(fract(p.x / 0.40 + 0.5) - 0.5);
    let ring = block(p - vec2<f32>(0.0, 0.34), vec2<f32>(0.44, 0.075));
    return min(max(max(x - 0.44, p.y - 0.20), (points - p.y) * 0.66), ring);
}

// Metal under this light, on a slope that faces `slope` of the way to it.
fn lit(slope: f32) -> vec3<f32> {
    let bright = mix(params.metal.rgb, vec3<f32>(1.0, 0.95, 0.84), 0.45);
    let dark = params.metal.rgb * 0.30;
    return mix(mix(params.metal.rgb * 0.82, dark, clamp(-slope, 0.0, 1.0)), bright, clamp(slope, 0.0, 1.0));
}

// The mark, read four times to the pixel: it is larger than it is shown.
fn mark(p: vec2<f32>, pixel: f32) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var i = 0; i < 4; i = i + 1) {
        let step = (vec2<f32>(f32(i % 2), f32(i / 2)) - 0.5) * 0.5 * pixel;
        let uv = 0.5 + (p + step) / 2.0;
        sum = sum + textureSampleLevel(picture, picture_sampler, uv, 0.0).rgb;
    }
    return sum * 0.25;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let p = (in.uv - 0.5) * 2.0 * HALF;
    let pixel = max(fwidth(p.x), 0.002);
    let aa = pixel * 0.75;
    let edge = shield(p);
    let shadow = 0.50 * (1.0 - smoothstep(-0.05, 0.13, shield(p - vec2<f32>(0.0, 0.05))));
    let there = fill(edge, aa);

    var rgb: vec3<f32>;
    if params.shape.w > 0.5 {
        rgb = mark(p, pixel);
    } else {
        rgb = mix(params.low.rgb, params.high.rgb, fill(-parted(p), aa));
        // Enamel: deeper towards the foot, with a soft light over the shoulder.
        rgb = rgb * (1.10 - 0.34 * (p.y + 0.9) * 0.5);
        let gleam = p - vec2<f32>(-0.34, -0.46);
        rgb = rgb + vec3<f32>(0.10, 0.09, 0.07) * exp(-dot(gleam, gleam) * 5.0);
        // A little above the middle, where a shield's weight is.
        let at = (p - vec2<f32>(0.0, select(-0.07, 0.0, is(params.shape.x, 1.0)))) / 0.94;
        let d = charge(at);
        rgb = rgb * (1.0 - 0.55 * fill(charge(at - vec2<f32>(0.03, 0.055)), 0.05));
        let slope = clamp((charge(at + LIGHT * 0.05) - d) / 0.05, -1.0, 1.0);
        let near = 1.0 - smoothstep(0.02, 0.09, -d);
        rgb = mix(rgb, lit(0.16 + 0.75 * slope * near), fill(d, aa));
    }
    // The rim: a rounded band, lit where it faces the light.
    let out = clamp((shield(p + LIGHT * 0.04) - edge) / 0.04, -1.0, 1.0);
    let round = clamp((edge + 0.06) / 0.06, -1.0, 1.0);
    rgb = rgb * (1.0 - 0.55 * fill(edge + 0.10, 0.05) * (1.0 - fill(edge + 0.19, 0.06)));
    rgb = mix(rgb, lit(0.12 + 0.80 * out * round), fill(-edge - 0.115, aa));

    let grey = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722)) * vec3<f32>(0.62, 0.60, 0.56);
    rgb = mix(rgb, grey, params.how.x);
    let alpha = there + shadow * (1.0 - there);
    if alpha <= 0.002 {
        return vec4<f32>(0.0);
    }
    return vec4<f32>(rgb * there / alpha, alpha * params.how.y);
}
