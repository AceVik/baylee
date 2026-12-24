// The tree in the corner of the tavern, for one look of the season.
//
// The painting of the tree, what it does to the room around it (its shadow on
// the floor and the glow of its candles on the walls, one small picture), and
// the lights on it, which are not painted but shine here: flames flicker,
// glass balls glint, fairy lights and lanterns twinkle. What stands before the tree in the
// painting, the round table and the chair, is cut out of it by a mask, so
// that it may move aside in a window that cuts the painting at its side.
//
// The colour that comes out is multiplied by its alpha already, so that one
// quad can cover, darken and add light at once.
import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

const LIGHTS: i32 = 64;
const EACH: u32 = 8u;
const COLUMNS: f32 = 4.0;
const ROWS: f32 = 8.0;
const NONE: u32 = 255u;
const TAU: f32 = 6.2831853;

struct TreeParams {
    // Left, top, width and height of this node, of the tree, of what stands
    // before it (width 0: nothing does) and of its shadow and glow, all in
    // the same units of the window.
    node: vec4<f32>,
    tree: vec4<f32>,
    front: vec4<f32>,
    around: vec4<f32>,
    // How much of it is there, whether anything may move (0 or 1), and half
    // of what a pixel of the screen covers of the picture, across and down.
    look: vec4<f32>,
    // Each light: its middle and size in tree heights, and its phase plus
    // what it is (0 candle, 1 ball, 2 fairy light, 3 star).
    lights: array<vec4<f32>, 64>,
    colours: array<vec4<f32>, 64>,
    // Eight lights for each of the 4 x 8 parts of the tree, one a byte.
    cells: array<vec4<u32>, 16>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: TreeParams;
@group(1) @binding(1) var tree_picture: texture_2d<f32>;
@group(1) @binding(2) var picture_sampler: sampler;
@group(1) @binding(3) var around_picture: texture_2d<f32>;
@group(1) @binding(4) var front_picture: texture_2d<f32>;

// Where a point of the window lies in a rectangle, 0 to 1.
fn within(at: vec2<f32>, area: vec4<f32>) -> vec2<f32> {
    return (at - area.xy) / area.zw;
}

fn inside(uv: vec2<f32>) -> f32 {
    return step(0.0, uv.x) * step(uv.x, 1.0) * step(0.0, uv.y) * step(uv.y, 1.0);
}

// The picture is up to four times as large as it is drawn, and out of focus at
// the close table: four taps of it
// do both.
fn tree_at(uv: vec2<f32>) -> vec4<f32> {
    let d = params.look.zw * 0.5;
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 4; i = i + 1) {
        let corner = vec2<f32>(f32(i & 1), f32(i >> 1u)) * 2.0 - 1.0;
        let here = textureSampleLevel(tree_picture, picture_sampler, uv + corner * d, 0.0);
        sum = sum + vec4<f32>(here.rgb * here.a, here.a);
    }
    return sum * 0.25;
}

// A flame: three waves that never fall together, 0.55 to 1.
fn flame(t: f32, phase: f32) -> f32 {
    let slow = sin(TAU * (0.9 * t + phase * 3.0));
    let quick = sin(TAU * (2.7 * t + phase * 7.0)) * (0.6 + 0.4 * slow);
    let small = sin(TAU * (6.1 * t + phase * 13.0));
    return 0.78 + 0.08 * slow + 0.10 * quick + 0.04 * small;
}

// The breath everything has that may not move: twelve seconds long.
fn breath(t: f32, phase: f32) -> f32 {
    return 0.84 + 0.12 * sin(TAU * (t / 12.0 + phase * 0.35));
}

// A round light with a soft skirt that ends where its reach does.
fn halo(d: f32, core: f32, skirt: f32, reach: f32) -> f32 {
    let edge = clamp(1.0 - d / reach, 0.0, 1.0);
    return (core * exp(-d * d * 2.2) + skirt / (1.0 + d * d * 0.9)) * edge * edge;
}

// The light of one of them at this point of the tree, in tree heights.
fn shine(light: vec4<f32>, colour: vec3<f32>, at: vec2<f32>, t: f32) -> vec3<f32> {
    let moves = params.look.y;
    let kind = i32(floor(light.w));
    let phase = fract(light.w);
    let to = (at - light.xy) / light.z;
    let d = length(to);
    if kind == 0 {
        let burns = mix(breath(t, phase), flame(t, phase), moves);
        return colour * halo(d, 0.85, 0.20, 9.0) * burns;
    }
    if kind == 1 {
        // The candles in its glass, and now and then a glint on its shoulder.
        let glass = colour * halo(d, 0.10, 0.05, 2.4);
        let turn = fract(t / (5.0 + 6.0 * phase) + phase);
        let up = smoothstep(0.0, 0.035, turn) * (1.0 - smoothstep(0.035, 0.11, turn));
        let s = abs(to - vec2<f32>(-0.34, -0.38));
        let rays = exp(-s.x * 3.2 - s.y * 16.0) + exp(-s.y * 3.2 - s.x * 16.0);
        let spark = exp(-dot(s, s) * 26.0);
        let glint = (rays * 0.75 + spark) * up * moves * step(d, 2.4);
        return glass + (0.45 * colour + vec3<f32>(0.75, 0.62, 0.42)) * glint;
    }
    if kind == 2 {
        let twinkle = 0.5 + 0.5 * sin(TAU * (t * (0.22 + 0.25 * phase) + phase));
        // A lantern is larger than a fairy light, and calmer.
        let low = mix(0.30, 0.72, smoothstep(0.003, 0.006, light.z));
        let on = mix(breath(t, phase) * 0.8, low + (1.0 - low) * twinkle * twinkle, moves);
        return colour * halo(d, 0.9, 0.12, 7.0) * on;
    }
    // The star: a glow, and faint rays that turn once in a minute and a half.
    let angle = atan2(to.y, to.x) + t * 0.07 * moves;
    let rays = pow(0.5 + 0.5 * cos(angle * 8.0), 6.0) * exp(-d * 0.9) * smoothstep(0.5, 1.2, d);
    let glows = breath(t * mix(1.0, 1.7, moves), phase);
    return colour * (halo(d, 0.16, 0.12, 3.6) + 0.20 * rays * smoothstep(3.6, 2.0, d)) * glows;
}

fn lights(at: vec2<f32>, wide: f32, t: f32) -> vec3<f32> {
    let part = clamp(
        floor(at * vec2<f32>(COLUMNS / wide, ROWS)),
        vec2<f32>(0.0),
        vec2<f32>(COLUMNS, ROWS) - 1.0,
    );
    let first = u32(part.y * COLUMNS + part.x) * EACH;
    var sum = vec3<f32>(0.0);
    for (var i = first; i < first + EACH; i = i + 1u) {
        let word = params.cells[i / 16u][(i / 4u) % 4u];
        let n = (word >> ((i % 4u) * 8u)) & 255u;
        if n == NONE {
            break;
        }
        sum = sum + shine(params.lights[n], params.colours[n].rgb, at, t);
    }
    return sum;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let t = globals.time;
    let window = params.node.xy + in.uv * params.node.zw;

    let uv = within(window, params.tree);
    var tree = vec4<f32>(0.0);
    if inside(uv) > 0.5 {
        tree = tree_at(uv);
    }
    // Its shadow is alpha, the candles' glow on the walls is colour.
    let there = within(window, params.around);
    let around = textureSampleLevel(around_picture, picture_sampler, there, 0.0) * inside(there);
    let burns = mix(breath(t, 0.0), 0.90 + 0.10 * flame(t * 0.6, 0.3), params.look.y);

    var rgb = around.rgb * burns * (1.0 - tree.a) + tree.rgb;
    var alpha = 1.0 - (1.0 - around.a) * (1.0 - tree.a);

    var before = 0.0;
    if params.front.z > 0.0 {
        let mask = within(window, params.front);
        before = textureSampleLevel(front_picture, picture_sampler, mask, 0.0).r * inside(mask);
    }
    rgb = rgb * (1.0 - before);
    alpha = alpha * (1.0 - before);

    let wide = params.tree.z / params.tree.w;
    let at = (window - params.tree.xy) / params.tree.w;
    // A little of the lights spills over what stands before the tree.
    rgb = rgb + lights(at, wide, t) * mix(1.0, 0.22, before);
    return vec4<f32>(rgb, alpha) * params.look.x;
}
