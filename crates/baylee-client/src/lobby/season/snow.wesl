// Snow, on the days the tree of December stands.
//
// Outdoors, over the painting behind the sign-in, it falls with the wind in up
// to five depths, from a dust far away to a few soft flakes right before the
// eye, and it lies along the lower edge and on what stands there. In the tavern
// one looks in from outside: frost has grown from the corners of the pane,
// and there the flakes are many and some of them near. Before the middle of the
// room only a few fine ones pass, which the warmth of the hearth and of the
// lamp over the table melts. No flake is before a face.
//
// Where a flake is at a moment follows from the renderer's clock alone. The
// flakes of one depth hang in the cells of a grid, one in a cell at most, and
// every column of the grid falls at its own pace, so that a pixel asks for
// one flake a depth however many fall. The colour that comes out is multiplied
// by its alpha already.
import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

const TAU: f32 = 6.2831853;
const DEPTHS: i32 = 5;
const WARM: i32 = 3;
const QUIET: i32 = 6;
const PANELS: i32 = 10;

// The rows of the picture that hold the bank and the cap, as shares of it
// (`art/baylee/lobby/holiday/prepare.rs`).
const BANK_TO: f32 = 0.725;
const CAP_FROM: f32 = 0.7645;
const CAP_TO: f32 = 0.9985;
// The cap's height to its width, how high it lies, and how much of the bank is
// under the window's edge.
const CAP_SHAPE: f32 = 0.0557;
const CAP_HIGH: f32 = 0.030;
const SUNK: f32 = 0.12;

struct SnowParams {
    // How much of it is there, whether anything may move (0 or 1), how much
    // detail there is (1 for all of it, 0 for less, -1 where the device is
    // struggling), and whether this is outdoors.
    look: vec4<f32>,
    // The node's width over its height, a pixel of the screen, how far the
    // frost keeps off the upper edge (0 where the beam lies over it), and how
    // high the bank at the lower edge is or the picture of the frost, in
    // heights of the node like every length here.
    size: vec4<f32>,
    // What keeps the snow off: left, top, right and bottom of what is quite
    // free of it, and how far round it the snow gets less. The last of the
    // fades is how many of the fine flakes pass before the middle of the room.
    warm: array<vec4<f32>, 3>,
    fades: vec4<f32>,
    // Faces, and what the players hold: no flake is before them.
    quiet: array<vec4<f32>, 6>,
    // The panels before it: left, top, width and height (width 0: none), and
    // the radius of its corners and whether snow lies on it.
    panels: array<vec4<f32>, 10>,
    rims: array<vec4<f32>, 10>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: SnowParams;
// In the tavern the frost at the rim of a pane of 16 to 9. Outdoors the bank
// along the lower edge, and under it the cap that lies on a panel.
@group(1) @binding(1) var picture: texture_2d<f32>;
@group(1) @binding(2) var picture_sampler: sampler;

// Two numbers from 0 to 1 for a cell of a depth (PCG).
fn roll(cell: vec2<i32>, depth: i32) -> vec4<f32> {
    var v = vec3<u32>(bitcast<u32>(cell.x), bitcast<u32>(cell.y), u32(depth) + 7u);
    v = v * 1664525u + 1013904223u;
    v.x = v.x + v.y * v.z;
    v.y = v.y + v.z * v.x;
    v.z = v.z + v.x * v.y;
    v = v ^ (v >> vec3<u32>(16u));
    v.x = v.x + v.y * v.z;
    v.y = v.y + v.z * v.x;
    v.z = v.z + v.x * v.y;
    return vec4<f32>(vec3<f32>(v & vec3<u32>(65535u)), f32(v.x >> 16u)) / 65535.0;
}

// How much of the snow is left at a point: none within what is warm.
fn left_of_it(at: vec2<f32>) -> f32 {
    var left = 1.0;
    for (var i = 0; i < WARM; i = i + 1) {
        let area = params.warm[i];
        if area.z > area.x {
            let off = max(max(area.xy - at, at - area.zw), vec2<f32>(0.0));
            left = left * smoothstep(0.0, 1.0, length(off) / params.fades[i]);
        }
    }
    return left;
}

// How much of a flake is left at a point: none before a face.
fn beside_faces(at: vec2<f32>) -> f32 {
    var left = 1.0;
    for (var i = 0; i < QUIET; i = i + 1) {
        let area = params.quiet[i];
        if area.z > area.x {
            let off = max(max(area.xy - at, at - area.zw), vec2<f32>(0.0));
            left = left * smoothstep(0.0, 0.045, length(off));
        }
    }
    return left;
}

// How near a point is to a corner of the pane, where the frost is.
fn by_the_frost(at: vec2<f32>) -> f32 {
    let inwards = min(at, vec2<f32>(params.size.x, 1.0) - at);
    return 1.0 - smoothstep(0.22, 0.80, length(inwards));
}

// One depth: how many cells to the height, how far it falls in a second, the
// size of a flake, and how much of what is behind it covers.
fn depth_of(i: i32, outdoors: bool) -> vec4<f32> {
    if outdoors {
        switch i {
            case 0: { return vec4<f32>(21.0, 0.052, 0.0017, 0.80); }
            case 1: { return vec4<f32>(12.0, 0.092, 0.0031, 0.90); }
            case 2: { return vec4<f32>(6.6, 0.150, 0.0056, 0.88); }
            case 3: { return vec4<f32>(33.0, 0.034, 0.0011, 0.62); }
            default: { return vec4<f32>(2.7, 0.260, 0.0150, 0.42); }
        }
    }
    switch i {
        case 0: { return vec4<f32>(13.0, 0.030, 0.0016, 0.55); }
        case 1: { return vec4<f32>(7.6, 0.046, 0.0028, 0.60); }
        case 2: { return vec4<f32>(5.2, 0.058, 0.0072, 0.55); }
        case 3: { return vec4<f32>(21.0, 0.021, 0.0011, 0.36); }
        default: { return vec4<f32>(2.8, 0.080, 0.0150, 0.34); }
    }
}

// How much of this pixel the flakes of one depth cover.
fn flakes(at: vec2<f32>, t: f32, i: i32, outdoors: bool) -> f32 {
    let depth = depth_of(i, outdoors);
    let cells = depth.x;
    // The wind comes and goes, and takes what is near further than what is
    // far, as everything near moves faster.
    let wind = select(
        0.16 * t + 0.9 * sin(0.19 * t),
        0.42 * t + 1.6 * sin(0.17 * t) + 0.6 * sin(0.43 * t + 1.0),
        outdoors,
    );
    var q = vec2<f32>(at.x - wind * depth.y, at.y) * cells;
    let column = i32(floor(q.x));
    let own = roll(vec2<i32>(column, 0), i + 40);
    q.y = q.y - t * depth.y * cells * (0.78 + 0.44 * own.x) + own.y * 64.0;
    let cell = vec2<i32>(column, i32(floor(q.y)));
    let one = roll(cell, i);
    if one.z > select(0.92, 0.62, outdoors) {
        return 0.0;
    }
    // It dances a little on its way down.
    let dance = sin(t * (0.7 + 0.9 * one.w) + one.w * 40.0);
    let middle = vec2<f32>(0.24 + 0.52 * one.x + 0.10 * dance, 0.24 + 0.52 * one.y);
    let to = (fract(q) - middle) / cells;
    // What is warm melts the whole flake, and cuts none in two.
    let place = at - to;
    var left = left_of_it(place) * beside_faces(place);
    if !outdoors {
        // Two depths, both of fine ones, reach past the frost.
        let near = by_the_frost(place);
        let many = 0.92 * select(near, mix(params.fades.w, 1.0, near), i < 2);
        left = left * (1.0 - smoothstep(many - 0.10, many + 0.001, one.z));
    }
    if left <= 0.0 {
        return 0.0;
    }
    let own_size = depth.z * (0.55 + 0.75 * one.w);
    // One smaller than a pixel is as large as one, and as much fainter.
    let least = max(own_size, params.size.y * 0.85);
    let size = least * (0.35 + 0.65 * left);
    // Loose at its rim, and the nearest are out of focus.
    let blurred = i == 4 || (i == 2 && !outdoors);
    let soft = select(params.size.y * 0.8 + size * 0.7, size * 1.1, blurred);
    let there = 1.0 - smoothstep(max(size - soft, 0.0), size + soft * 0.6, length(to));
    return there * depth.w * (own_size / least) * left * (0.45 + 0.55 * own.z) * (0.85 + 0.15 * dance);
}

// The frost on the pane at this point: how thick it is, and how much a crystal
// in it catches the light. It has grown from the corners, and the picture's own
// corner lies in each of the window's, whatever its shape.
fn frost(at: vec2<f32>, t: f32) -> vec2<f32> {
    let aspect = params.size.x;
    let inwards = vec2<f32>(min(at.x, aspect - at.x), min(at.y, 1.0 - at.y));
    var uv = inwards / vec2<f32>(16.0 / 9.0, 1.0) / params.size.w;
    if any(uv > vec2<f32>(0.5)) {
        return vec2<f32>(0.0);
    }
    var ends = (1.0 - smoothstep(0.26, 0.5, uv.x)) * (1.0 - smoothstep(0.26, 0.5, uv.y));
    // Under a line of words that lies on the painting itself there is none, and
    // the lower corners, nearer to what one reads, have less.
    if params.size.z > 0.0 {
        ends = ends * smoothstep(params.size.z, params.size.z + 0.07, at.y);
    }
    if at.x > aspect * 0.5 {
        uv.x = 1.0 - uv.x;
    }
    if at.y > 0.5 {
        uv.y = 1.0 - uv.y;
        ends = ends * 0.72;
    }
    let ice = pow(textureSampleLevel(picture, picture_sampler, uv, 0.0).r, 0.8) * ends * left_of_it(at);
    let q = at * 170.0;
    let one = roll(vec2<i32>(floor(q)), 60);
    let off = length(fract(q) - 0.25 - 0.5 * one.xy);
    let turn = fract(t / 9.0 + one.z);
    let up = smoothstep(0.0, 0.05, turn) * (1.0 - smoothstep(0.05, 0.18, turn));
    let spark = step(one.w, 0.22) * (1.0 - smoothstep(0.0, 0.24, off)) * mix(0.35, up, params.look.y);
    return vec2<f32>(ice, spark * smoothstep(0.15, 0.45, ice));
}

// The hearth's light on the ice, which comes and goes as the fire burns.
fn hearth(t: f32) -> f32 {
    return 0.5 + 0.22 * sin(TAU * 0.13 * t) + 0.16 * sin(TAU * 0.31 * t + 1.7) + 0.12 * sin(TAU * 0.71 * t + 4.0);
}

fn over(under: vec4<f32>, colour: vec3<f32>, alpha: f32) -> vec4<f32> {
    return vec4<f32>(colour * alpha + under.rgb * (1.0 - alpha), alpha + under.a * (1.0 - alpha));
}

// The cap on a panel this wide, at a place on it: painted from either end at
// its own size, and one half passes into the other in the middle.
fn cap(along: f32, wide: f32, down: f32) -> vec4<f32> {
    let long = max(CAP_HIGH / CAP_SHAPE, wide * 0.62);
    let v = mix(CAP_FROM, CAP_TO, clamp(down, 0.0, 1.0));
    let left = textureSampleLevel(picture, picture_sampler, vec2<f32>(along / long, v), 0.0);
    let right = textureSampleLevel(picture, picture_sampler, vec2<f32>(1.0 - (wide - along) / long, v), 0.0);
    return mix(left, right, smoothstep(0.42, 0.58, along / wide));
}

// How far a point is outside a panel with round corners, and less than nothing
// inside it.
fn outside(at: vec2<f32>, panel: vec4<f32>, radius: f32) -> f32 {
    let half = panel.zw * 0.5;
    let q = abs(at - panel.xy - half) - half + radius;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

// How much of the snow is seen beside the panels. They are glass, and what is
// behind their words stays as dark as the painting is there: no snow is.
fn beside(at: vec2<f32>) -> f32 {
    var clear = 1.0;
    for (var i = 0; i < PANELS; i = i + 1) {
        let panel = params.panels[i];
        if panel.z > 0.0 {
            clear = clear * smoothstep(-params.size.y, 0.0, outside(at, panel, params.rims[i].x));
        }
    }
    return clear;
}

// What has settled: the bank along the lower edge, higher towards the
// corners, and what lies on the panels.
fn settled(at: vec2<f32>) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    let high = params.size.w;
    let up = (1.0 - at.y) / high + SUNK;
    if up < 1.0 {
        let uv = vec2<f32>(at.x / params.size.x, (1.0 - up) * BANK_TO);
        let bank = textureSampleLevel(picture, picture_sampler, uv, 0.0);
        out = over(out, bank.rgb, bank.a);
    }
    for (var i = 0; i < PANELS; i = i + 1) {
        let panel = params.panels[i];
        let radius = params.rims[i].x;
        let along = at.x - panel.x;
        if params.rims[i].y < 0.5 || along <= 0.0 || along >= panel.z {
            continue;
        }
        if at.y > panel.y + radius || at.y < panel.y - CAP_HIGH {
            continue;
        }
        // The panel's corners are round, and the snow lies on them.
        let end = min(along, panel.z - along);
        let round = max(radius - end, 0.0);
        let ground = panel.y + radius - sqrt(max(radius * radius - round * round, 0.0));
        if at.y < ground + params.size.y {
            let snow = cap(along, panel.z, 1.0 - (ground - at.y) / CAP_HIGH);
            out = over(out, snow.rgb, snow.a);
        }
    }
    return out;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let at = in.uv * vec2<f32>(params.size.x, 1.0);
    // Where nothing may move, it is the picture of one moment.
    let t = mix(40.0, globals.time, params.look.y);
    let outdoors = params.look.w > 0.5;
    var out = vec4<f32>(0.0);
    if outdoors {
        out = settled(at);
    } else if params.size.w > 0.0 {
        let ice = frost(at, t);
        let warm = hearth(t);
        let colour = mix(vec3<f32>(0.42, 0.55, 0.76), vec3<f32>(0.66, 0.58, 0.54), 0.15 + 0.35 * warm);
        out = over(out, colour, min(ice.x * 0.62, 0.42) * (0.82 + 0.18 * warm));
        out = vec4<f32>(out.rgb + vec3<f32>(1.0, 0.92, 0.80) * ice.y * 0.55, out.a);
    }
    let depths = select(select(3, 2, params.look.z < -0.5), DEPTHS, params.look.z > 0.5);
    var clear = 1.0;
    for (var i = 0; i < depths; i = i + 1) {
        clear = clear * (1.0 - flakes(at, t, i, outdoors));
    }
    let white = select(vec3<f32>(0.80, 0.88, 1.0), vec3<f32>(0.93, 0.965, 1.0), outdoors);
    out = over(out, white, 1.0 - clear);
    return out * params.look.x * beside(at);
}
