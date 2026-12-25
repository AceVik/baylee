// The tree in the corner of the tavern, for one look of the season.
//
// The painting of the tree, what it does to the room around it (its shadow on
// the floor and the glow of its candles on the walls, one small picture), and
// the lights on it, which are not painted but shine here: flames flicker,
// glass balls glint, fairy lights and lanterns twinkle. What stands before the tree in the
// painting, the round table and the chair, is cut out of it by a mask, so
// that it may move aside in a window that cuts the painting at its side.
//
// The tree of December glimmers besides. Its candles light the needles and
// the ornaments near them, one more and one less from moment to moment. Its
// painted fairy lights twinkle, its painted highlights glitter one after the
// other as a gleam wanders over glass, ribbon, brass and the star, and every
// few seconds one of the brightest flashes. Where each of them sits was found
// in the painting itself (`art/baylee/lobby/holiday/prepare.rs`), and a second
// picture of the tree's own size says it.
//
// The colour that comes out is multiplied by its alpha already, so that one
// quad can cover, darken and add light at once.
import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

const COLUMNS: f32 = 6.0;
const ROWS: f32 = 12.0;
const EACH: u32 = 16u;
const NONE: u32 = 255u;
const TAU: f32 = 6.2831853;

// The colour of a fairy light, and of a highlight in the candles' light.
const FAIRY: vec3<f32> = vec3<f32>(1.0, 0.80, 0.46);
const GLINT: vec3<f32> = vec3<f32>(1.0, 0.86, 0.58);
// How strongly the candles light what hangs near them.
const WARMTH: f32 = 1.15;
// How long a highlight waits for its turn, and how long the gleam takes over
// the tree.
const TURNS: f32 = 9.0;
const GLEAMS: f32 = 13.0;
// How long after one flash the next comes.
const FLASHES: f32 = 5.2;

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
    // How much it glimmers, whether its highlights glitter (0: only what the
    // lights themselves do), and the first of the flashing lights and how
    // many there are.
    glimmer: vec4<f32>,
    // Each light: its middle and size in tree heights, and its phase plus
    // what it is (0 candle, 1 ball, 2 fairy light, 3 star, 4 a flash).
    lights: array<vec4<f32>, 64>,
    colours: array<vec4<f32>, 64>,
    // Sixteen lights for each of the 6 x 12 parts of the tree, one a byte.
    cells: array<vec4<u32>, 72>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: TreeParams;
@group(1) @binding(1) var tree_picture: texture_2d<f32>;
@group(1) @binding(2) var picture_sampler: sampler;
@group(1) @binding(3) var around_picture: texture_2d<f32>;
@group(1) @binding(4) var front_picture: texture_2d<f32>;
// Red: the halo of a painted fairy light. Blue: the small star of a painted
// highlight. Green: the number of either. Alpha: how glossy it is here.
@group(1) @binding(5) var shining_picture: texture_2d<f32>;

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

// What shines and what glitters here, likewise. A number is no colour and is
// not mixed with its neighbour's.
fn shining_at(uv: vec2<f32>) -> vec4<f32> {
    let d = params.look.zw * 0.5;
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 4; i = i + 1) {
        let corner = vec2<f32>(f32(i & 1), f32(i >> 1u)) * 2.0 - 1.0;
        sum = sum + textureSampleLevel(shining_picture, picture_sampler, uv + corner * d, 0.0);
    }
    let size = vec2<f32>(textureDimensions(shining_picture));
    let number = textureLoad(shining_picture, vec2<i32>(clamp(uv, vec2<f32>(0.0), vec2<f32>(0.999)) * size), 0).g;
    return vec4<f32>(sum.r * 0.25, number, sum.b * 0.25, sum.a * 0.25);
}

// A number from 0 to 1 for a count (PCG).
fn roll(n: u32) -> f32 {
    let a = n * 747796405u + 2891336453u;
    let b = ((a >> ((a >> 28u) + 4u)) ^ a) * 277803737u;
    return f32(((b >> 22u) ^ b) & 65535u) / 65535.0;
}

// A flame: it burns steadily with a slow sway, and now and then a draught
// takes it for a moment, each at a time of its own. 0.4 to 1.
fn flame(t: f32, phase: f32) -> f32 {
    let slow = sin(TAU * (0.31 * t + phase * 3.0)) + sin(TAU * (0.83 * t + phase * 7.0));
    let wind = sin(TAU * (0.093 * t + phase * 5.0)) * sin(TAU * (0.151 * t + phase * 11.0));
    let taken = smoothstep(0.30, 0.80, wind);
    let shakes = 0.5 + 0.30 * sin(TAU * (4.3 * t + phase * 13.0)) + 0.20 * sin(TAU * (7.9 * t + phase * 17.0));
    return 0.90 + 0.045 * slow - 0.42 * taken * shakes;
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

// What the lights do at one point of the tree: the light they send out, the
// light that falls on what is painted there, their sharp glints, and how far
// aside the painted flame comes from.
struct Lit {
    sent: vec3<f32>,
    fallen: vec3<f32>,
    glints: vec3<f32>,
    bent: vec2<f32>,
}

// A flame leans and stretches on its wick, and what is beside it keeps still.
// `to` is where the point lies from its middle, in its sizes.
fn bent(to: vec2<f32>, t: f32, phase: f32, burns: f32) -> vec2<f32> {
    let up = (1.15 - to.y) / 2.4;
    if up <= 0.0 || up >= 1.5 || abs(to.x) >= 1.2 {
        return vec2<f32>(0.0);
    }
    let sways = 0.20 * sin(TAU * (0.53 * t + phase * 9.0)) + 0.50 * (0.9 - burns) * sin(TAU * (2.9 * t + phase * 5.0));
    let much = (1.0 - smoothstep(0.55, 1.2, abs(to.x))) * (1.0 - smoothstep(1.05, 1.5, up));
    return vec2<f32>(-sways * up * up, (0.95 - burns) * 0.7 * up) * much;
}

// The rays of a flash, at `to` in its sizes and as bright as `up` says: a
// long cross, a short one between its arms, and a core.
fn flash(to: vec2<f32>, up: f32) -> f32 {
    let s = abs(to);
    let turned = abs(vec2<f32>(to.x + to.y, to.x - to.y)) * 0.7071;
    let long = 1.0 + 3.4 * up;
    let rays = exp(-s.x / long - s.y * 3.4) + exp(-s.y / long - s.x * 3.4);
    let short = exp(-turned.x * 0.9 - turned.y * 5.0) + exp(-turned.y * 0.9 - turned.x * 5.0);
    let d = length(to);
    let edge = clamp(1.0 - d / 14.0, 0.0, 1.0);
    return (0.75 * rays + 0.30 * short + 1.1 * exp(-d * d * 0.8) + 0.10 / (1.0 + d * d * 0.25)) * up * edge;
}

// Adds what one light does at this point of the tree, in tree heights.
fn shine(lit: ptr<function, Lit>, n: u32, at: vec2<f32>, t: f32) {
    let light = params.lights[n];
    let colour = params.colours[n].rgb;
    let moves = params.look.y;
    let much = params.glimmer.x;
    let kind = i32(floor(light.w));
    let phase = fract(light.w);
    let to = (at - light.xy) / light.z;
    let d = length(to);
    if kind == 0 {
        if d >= 17.0 {
            return;
        }
        let burns = mix(breath(t, phase), flame(t, phase), moves);
        if d < 9.0 {
            (*lit).sent = (*lit).sent + colour * halo(d, 0.85, 0.20, 9.0) * burns;
        }
        if much > 0.0 {
            let edge = 1.0 - d / 17.0;
            (*lit).fallen = (*lit).fallen + colour * burns * edge * edge / (1.0 + d * d * 0.045);
            (*lit).bent = (*lit).bent + bent(to, t, phase, burns) * light.z * moves * much;
        }
        return;
    }
    if kind == 1 {
        if d >= 2.4 {
            return;
        }
        // The candles in its glass, and now and then a glint on its shoulder.
        (*lit).sent = (*lit).sent + colour * halo(d, 0.10, 0.05, 2.4);
        if much > 0.0 {
            // Their reflection swims a little, as the flames do.
            let swims = vec2<f32>(sin(t * 0.43 + phase * 40.0), cos(t * 0.31 + phase * 23.0)) * 0.10 * moves;
            let off = to - vec2<f32>(0.36, -0.38) - swims;
            let near = mix(breath(t, phase), flame(t, phase), moves);
            let glows = 0.55 * exp(-dot(off, off) * 11.0) * near * near * (1.0 - smoothstep(0.8, 1.0, d));
            (*lit).sent = (*lit).sent + mix(colour, GLINT, 0.45) * glows * much;
            return;
        }
        let turn = fract(t / (5.0 + 6.0 * phase) + phase);
        let up = smoothstep(0.0, 0.035, turn) * (1.0 - smoothstep(0.035, 0.11, turn));
        let s = abs(to - vec2<f32>(-0.34, -0.38));
        let rays = exp(-s.x * 3.2 - s.y * 16.0) + exp(-s.y * 3.2 - s.x * 16.0);
        let spark = exp(-dot(s, s) * 26.0);
        let glint = (rays * 0.75 + spark) * up * moves;
        (*lit).sent = (*lit).sent + (0.45 * colour + vec3<f32>(0.75, 0.62, 0.42)) * glint;
        return;
    }
    if kind == 2 {
        if d >= 7.0 {
            return;
        }
        let twinkle = 0.5 + 0.5 * sin(TAU * (t * (0.22 + 0.25 * phase) + phase));
        // A lantern is larger than a fairy light, and calmer.
        let low = mix(0.30, 0.72, smoothstep(0.003, 0.006, light.z));
        let on = mix(breath(t, phase) * 0.8, low + (1.0 - low) * twinkle * twinkle, moves);
        (*lit).sent = (*lit).sent + colour * halo(d, 0.9, 0.12, 7.0) * on;
        return;
    }
    if kind == 3 {
        if d >= 3.6 {
            return;
        }
        // The star: a glow, and faint rays that turn once in a minute and a half.
        let angle = atan2(to.y, to.x) + t * 0.07 * moves;
        let rays = pow(0.5 + 0.5 * cos(angle * 8.0), 6.0) * exp(-d * 0.9) * smoothstep(0.5, 1.2, d);
        let glows = breath(t * mix(1.0, 1.7, moves), phase);
        (*lit).sent = (*lit).sent + colour * (halo(d, 0.16, 0.12, 3.6) + 0.20 * rays * smoothstep(3.6, 2.0, d)) * glows;
        return;
    }
    // One of the flashes, if it is its turn.
    let turn = t / FLASHES;
    let step_of = floor(turn);
    let count = params.glimmer.w;
    let chosen = params.glimmer.z + (step_of * 5.0 + floor(roll(u32(step_of)) * 3.0)) % count;
    if d >= 14.0 || abs(f32(n) - chosen) > 0.5 {
        return;
    }
    let age = (turn - step_of) * FLASHES;
    let up = smoothstep(0.0, 0.28, age) * exp(-max(age - 0.28, 0.0) * 2.6);
    (*lit).glints = (*lit).glints + colour * flash(to, up) * moves * much;
}

fn lights(at: vec2<f32>, wide: f32, t: f32) -> Lit {
    var lit = Lit(vec3<f32>(0.0), vec3<f32>(0.0), vec3<f32>(0.0), vec2<f32>(0.0));
    let part = clamp(
        floor(at * vec2<f32>(COLUMNS / wide, ROWS)),
        vec2<f32>(0.0),
        vec2<f32>(COLUMNS, ROWS) - 1.0,
    );
    let four = params.cells[u32(part.y * COLUMNS + part.x)];
    for (var i = 0u; i < EACH; i = i + 1u) {
        let n = (four[i / 4u] >> ((i % 4u) * 8u)) & 255u;
        if n == NONE {
            break;
        }
        shine(&lit, n, at, t);
    }
    return lit;
}

// The painted highlights and fairy lights, and the gleam over what is glossy.
// Gives the light added, and by how much more what is painted there shines.
fn glitter(uv: vec2<f32>, at: vec2<f32>, t: f32) -> vec4<f32> {
    let here = shining_at(uv);
    let moves = params.look.y;
    let number = u32(here.g * 255.0 + 0.5);
    let own = roll(number);
    // Each fairy light has its own pace, and is never quite out.
    let twinkle = 0.5 + 0.5 * sin(TAU * (t * (0.09 + 0.17 * own) + own * 31.0));
    let on = mix(0.62, 0.30 + 0.70 * twinkle * twinkle, moves);
    var light = FAIRY * here.r * on;
    // The highlights take their turns along the tree, and not everyone takes
    // every turn.
    let turn = t / TURNS - dot(at, vec2<f32>(0.9, 0.62)) - 0.16 * own;
    let w = fract(turn) * TURNS;
    let takes = step(roll(number * 131u + u32(floor(turn) + 64.0)), 0.42);
    let up = smoothstep(0.0, 0.30, w) * (1.0 - smoothstep(0.30, 1.25, w)) * takes;
    light = light + GLINT * here.b * mix(0.45 * step(own, 0.25), 1.25 * up, moves);
    let gleam = pow(0.5 + 0.5 * cos(TAU * (dot(at, vec2<f32>(1.5, 0.75)) - t / GLEAMS)), 12.0);
    return vec4<f32>(light, here.a * gleam * moves);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let t = globals.time;
    let window = params.node.xy + in.uv * params.node.zw;
    let wide = params.tree.z / params.tree.w;
    let at = (window - params.tree.xy) / params.tree.w;
    let lit = lights(at, wide, t);

    let uv = within(window, params.tree);
    var tree = vec4<f32>(0.0);
    var glints = lit.glints;
    var glows = lit.sent;
    if inside(uv) > 0.5 {
        tree = tree_at(uv + lit.bent * vec2<f32>(1.0 / wide, 1.0));
        if params.glimmer.y > 0.5 {
            let more = glitter(uv, at, t) * params.glimmer.x;
            glints = glints + more.rgb;
            // Where the painting is brightest there, the gleam is.
            let bright = dot(tree.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
            tree = vec4<f32>(tree.rgb * (1.0 + more.a * (0.8 + 5.0 * bright)), tree.a);
        }
        tree = vec4<f32>(tree.rgb * (1.0 + lit.fallen * WARMTH), tree.a);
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

    // A little of the lights spills over what stands before the tree, and
    // nothing of a glint does.
    rgb = rgb + glows * mix(1.0, 0.22, before) + glints * (1.0 - before);
    return vec4<f32>(rgb, alpha) * params.look.x;
}
