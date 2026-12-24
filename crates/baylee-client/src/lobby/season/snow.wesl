// Snow, on the days a tree stands in the tavern.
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
// one flake a depth however many fall. Nearly every pixel has none, and it is
// left as early as can be: this covers the whole window, and on a large screen
// each step here is done eight million times a frame. The colour that comes out
// is multiplied by its alpha already.
import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

const TAU: f32 = 6.2831853;
const WARM: i32 = 3;
const QUIET: i32 = 6;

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
    // detail there is (1 for all of it, 0 for less), and whether this is
    // outdoors.
    look: vec4<f32>,
    // The node's width over its height, a pixel of the screen, how far the
    // frost keeps off the upper edge (0 where the beam lies over it), and how
    // high the bank at the lower edge is or the picture of the frost, in
    // heights of the node like every length here.
    size: vec4<f32>,
    // What keeps the snow off: left, top, right and bottom of what is quite
    // free of it, and how far round it the snow gets less. The last of the
    // fades is how many of the fine flakes pass before the middle of the room.
    // Outdoors, where nothing is warm, the first two are how many panels have
    // snow on them, and how many there are.
    warm: array<vec4<f32>, 3>,
    fades: vec4<f32>,
    // Faces, and what the players hold: no flake is before them.
    quiet: array<vec4<f32>, 6>,
    // The panels before it: left, top, width and height (width 0: none), and
    // the radius of its corners. Those with snow on them are the first.
    panels: array<vec4<f32>, 14>,
    rims: array<vec4<f32>, 14>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: SnowParams;
// In the tavern the frost at the rim of a pane of 16 to 9. Outdoors the bank
// along the lower edge, and under it the cap that lies on a panel.
@group(1) @binding(1) var picture: texture_2d<f32>;
@group(1) @binding(2) var picture_sampler: sampler;

// Four numbers from 0 to 1 for a cell.
fn roll(cell: vec2<f32>) -> vec4<f32> {
    var p = fract(cell.xyxy * vec4<f32>(0.1031, 0.1030, 0.0973, 0.1099));
    p = p + dot(p, p.wzxy + 33.33);
    return fract((p.xxyz + p.yzzw) * p.zywx);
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

// Where the wind has taken the flakes by now: it comes and goes, and takes what
// is near further than what is far, as everything near moves faster.
fn wind(t: f32, outdoors: bool) -> f32 {
    if outdoors {
        return 0.42 * t + 1.6 * sin(0.17 * t) + 0.6 * sin(0.43 * t + 1.0);
    }
    return 0.16 * t + 0.9 * sin(0.19 * t);
}

// How much of this pixel the flakes of one depth cover. `depth` is how many
// cells there are to the height, how far it falls in a second, the size of a
// flake, and how much of what is behind it one covers; `i` tells it from the
// others. `many` is the share of the cells that have a flake, and with `thins`
// those at the end of it are faint. `left` is how much the warmth leaves.
fn flakes(at: vec2<f32>, t: f32, wind: f32, depth: vec4<f32>, i: f32, many: f32, thins: bool, blurred: bool, left: f32) -> f32 {
    let cells = depth.x;
    let x = (at.x - wind * depth.y) * cells;
    let column = floor(x);
    // Steps of an irrational length keep any two neighbours apart.
    let own = fract(column * vec3<f32>(0.6180340, 0.7548777, 0.5698403) + i * vec3<f32>(0.37, 0.61, 0.17));
    let y = (at.y - t * depth.y * (0.78 + 0.44 * own.x)) * cells + own.y * 64.0;
    let row = floor(y);
    let one = roll(vec2<f32>(column + i * 17.0, row + i * 57.0));
    let off = vec2<f32>(x - column, y - row) - 0.24 - 0.52 * one.xy;
    let pixel = params.size.y;
    let widest = (max(depth.z * 1.3, pixel * 0.85) * 1.7 + pixel * 0.5) * cells;
    if one.z >= many || abs(off.x) >= widest + 0.10 || abs(off.y) >= widest {
        return 0.0;
    }
    // It dances a little on its way down.
    let dance = sin(t * (0.7 + 0.9 * one.w) + one.w * 40.0);
    let to = vec2<f32>(off.x - 0.10 * dance, off.y) / cells;
    var there = left * beside_faces(at - to);
    if thins {
        there = there * (1.0 - smoothstep(many - 0.10, many, one.z));
    }
    let own_size = depth.z * (0.55 + 0.75 * one.w);
    // One smaller than a pixel is as large as one, and as much fainter.
    let least = max(own_size, pixel * 0.85);
    let size = least * (0.35 + 0.65 * there);
    // Loose at its rim, and the nearest are out of focus.
    let soft = select(pixel * 0.8 + size * 0.7, size * 1.1, blurred);
    let covers = 1.0 - smoothstep(max(size - soft, 0.0), size + soft * 0.6, length(to));
    return covers * depth.w * (own_size / least) * there * (0.45 + 0.55 * own.z) * (0.85 + 0.15 * dance);
}

// How much of this pixel all the flakes at the sign-in cover.
fn falling(at: vec2<f32>, t: f32, detail: f32) -> f32 {
    let w = wind(t, true);
    let many = 0.62;
    var clear = 1.0 - flakes(at, t, w, vec4<f32>(21.0, 0.052, 0.0017, 0.80), 0.0, many, false, false, 1.0);
    clear = clear * (1.0 - flakes(at, t, w, vec4<f32>(12.0, 0.092, 0.0031, 0.90), 1.0, many, false, false, 1.0));
    clear = clear * (1.0 - flakes(at, t, w, vec4<f32>(6.6, 0.150, 0.0056, 0.88), 2.0, many, false, false, 1.0));
    if detail > 0.5 {
        clear = clear * (1.0 - flakes(at, t, w, vec4<f32>(33.0, 0.034, 0.0011, 0.62), 3.0, many, false, false, 1.0));
        clear = clear * (1.0 - flakes(at, t, w, vec4<f32>(2.7, 0.260, 0.0150, 0.42), 4.0, many, false, true, 1.0));
    }
    return 1.0 - clear;
}

// And those before the pane, of which only two depths, both of fine ones,
// reach past the frost.
fn passing(at: vec2<f32>, t: f32, detail: f32, left: f32) -> f32 {
    let near = by_the_frost(at);
    let fine = 0.92 * mix(params.fades.w, 1.0, near);
    if fine <= 0.0 {
        return 0.0;
    }
    let w = wind(t, false);
    var clear = 1.0 - flakes(at, t, w, vec4<f32>(13.0, 0.030, 0.0016, 0.55), 0.0, fine, true, false, left);
    clear = clear * (1.0 - flakes(at, t, w, vec4<f32>(7.6, 0.046, 0.0028, 0.60), 1.0, fine, true, false, left));
    if near > 0.0 {
        let many = 0.92 * near;
        clear = clear * (1.0 - flakes(at, t, w, vec4<f32>(5.2, 0.058, 0.0072, 0.55), 2.0, many, true, true, left));
        if detail > 0.5 {
            clear = clear * (1.0 - flakes(at, t, w, vec4<f32>(21.0, 0.021, 0.0011, 0.36), 3.0, many, true, false, left));
            clear = clear * (1.0 - flakes(at, t, w, vec4<f32>(2.8, 0.080, 0.0150, 0.34), 4.0, many, true, true, left));
        }
    }
    return 1.0 - clear;
}

// The frost on the pane at this point: how thick it is, and how much a crystal
// in it catches the light. It has grown from the corners, and the picture's own
// corner lies in each of the window's, whatever its shape.
fn frost(at: vec2<f32>, t: f32, left: f32) -> vec2<f32> {
    let aspect = params.size.x;
    let inwards = vec2<f32>(min(at.x, aspect - at.x), min(at.y, 1.0 - at.y));
    var uv = inwards / vec2<f32>(16.0 / 9.0, 1.0) / params.size.w;
    if any(uv >= vec2<f32>(0.5)) {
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
    let ice = pow(textureSampleLevel(picture, picture_sampler, uv, 0.0).r, 0.8) * ends * left;
    let q = at * 170.0;
    let one = roll(floor(q) + 60.0);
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
    for (var i = 0; i < i32(params.fades.y); i = i + 1) {
        clear = clear * smoothstep(-params.size.y, 0.0, outside(at, params.panels[i], params.rims[i].x));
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
    for (var i = 0; i < i32(params.fades.x); i = i + 1) {
        let panel = params.panels[i];
        let radius = params.rims[i].x;
        let along = at.x - panel.x;
        if along <= 0.0 || along >= panel.z || at.y > panel.y + radius || at.y < panel.y - CAP_HIGH {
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
    let detail = params.look.z;
    if params.look.w > 0.5 {
        let out = over(settled(at), vec3<f32>(0.93, 0.965, 1.0), falling(at, t, detail));
        if out.a <= 0.0 {
            discard;
        }
        return out * params.look.x * beside(at);
    }
    // Most of the table and the fire are too warm for any.
    let left = left_of_it(at);
    if left <= 0.0 {
        discard;
    }
    var out = vec4<f32>(0.0);
    let ice = frost(at, t, left);
    if ice.x > 0.0 {
        let warm = hearth(t);
        let colour = mix(vec3<f32>(0.42, 0.55, 0.76), vec3<f32>(0.66, 0.58, 0.54), 0.15 + 0.35 * warm);
        out = over(out, colour, min(ice.x * 0.62, 0.42) * (0.82 + 0.18 * warm));
        out = vec4<f32>(out.rgb + vec3<f32>(1.0, 0.92, 0.80) * ice.y * 0.55, out.a);
    }
    out = over(out, vec3<f32>(0.80, 0.88, 1.0), passing(at, t, detail, left));
    if out.a <= 0.0 {
        discard;
    }
    return out * params.look.x;
}
