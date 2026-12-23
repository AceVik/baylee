// The lobby's three paintings: the tavern with a round table in front of it,
// the same table from close, and the guest book from above.
//
// One quad over the whole window: the master picture, more of the room at
// either side where the window is wider than the picture, and a second
// painting of the same table, lit, which shows only through soft ellipses.
// The film of the tavern lies over this in a node of its own (`vista.wesl`,
// set in). Whatever moves by itself here reads the renderer's clock, so that
// nothing is uploaded for it.
import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

const LIGHTS: i32 = 10;
const PLATES: i32 = 3;

struct HomeParams {
    // Where the master lies in this node: left, top, width, height, each a
    // share of the node's own size.
    master: vec4<f32>,
    // The scene's presence, whether anything may move by itself (0 or 1),
    // what lies beside the picture (0: nothing is seen there, 1: its wings,
    // 2: the dark), and how many of the master's pixels one of the screen
    // covers.
    look: vec4<f32>,
    // An ellipse of light each: its middle and its two radii, as shares of
    // the master.
    shapes: array<vec4<f32>, 10>,
    // The same light's strength: at rest, what the flame's flicker adds,
    // what the slow breath adds, and what the invitation adds.
    powers: array<vec4<f32>, 10>,
    // When the wait for the next invitation began, in the renderer's clock,
    // and how much of the words is there.
    since: vec4<f32>,
    // Where raised letters stand on brass: the plate's middle and half its
    // size in the master's pixels (nothing: no letters), and the rows of the
    // matrix that lays the picture straight for them.
    plates: array<vec4<f32>, 3>,
    turns: array<vec4<f32>, 3>,
    // The lit painting's first row and its height in the master's pixels,
    // whether dust hangs over the table (0 or 1), and the row under which
    // the lit one may show: above it people sit.
    band: vec4<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: HomeParams;
@group(1) @binding(1) var master_picture: texture_2d<f32>;
@group(1) @binding(2) var picture_sampler: sampler;
@group(1) @binding(3) var lit_picture: texture_2d<f32>;
@group(1) @binding(4) var left_wing: texture_2d<f32>;
@group(1) @binding(5) var right_wing: texture_2d<f32>;

// The master's size, and what the other pictures cover of it.
const MASTER: vec2<f32> = vec2<f32>(2720.0, 1536.0);
const WING_OUT: f32 = 432.0;
const WING_WIDTH: f32 = 572.0;
// Screens sold as 21:9 are up to 2.39 times as wide as high, a little more
// than the painting: the wings give way this far, and where even that does
// not reach they end in the dark over this width.
const WING_GIVES: f32 = 60.0;
const WING_ENDS: f32 = 170.0;
// The width over which a painting without wings ends in the dark.
const EDGE_ENDS: f32 = 163.0;
// #0d0907 in linear light: what stands beyond the wings.
const BEYOND: vec3<f32> = vec3<f32>(0.004025, 0.002732, 0.002125);

// The dust in the lantern's light, in the master's own pixels: where it may
// be, which is all table and no figure, how it drifts in a second, and how
// large and how bright a mote gets.
const DUST_FROM: vec2<f32> = vec2<f32>(1088.0, 1198.0);
const DUST_OVER: vec2<f32> = vec2<f32>(843.0, 184.0);
const DUST_DRIFT: vec2<f32> = vec2<f32>(-6.6, -5.4);
const DUST_LIGHT: vec3<f32> = vec3<f32>(1.0, 0.75, 0.40);
const MOTES: i32 = 12;

// The brightest that brass gets behind raised letters, and how much of what
// lies above that is kept: a highlight there would swallow them.
const BRASS: f32 = 0.19;
const GLEAM: f32 = 0.1;
// The plates' own colour where no light falls on them, at a brightness of one.
const METAL: vec3<f32> = vec3<f32>(1.74, 0.86, 0.21);

const TAU: f32 = 6.2831853;

fn picture(t: texture_2d<f32>, uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(t, picture_sampler, uv, 0.0);
}

// The room without any light of ours, at a point of the master in its own
// pixels.
fn room(at: vec2<f32>) -> vec3<f32> {
    let half_texel = vec2<f32>(0.5);
    let inner = clamp(at, half_texel, MASTER - half_texel);
    var rgb = picture(master_picture, inner / MASTER).rgb;
    if params.look.z > 1.5 {
        let from_the_edge = min(at.x, MASTER.x - at.x);
        rgb = mix(BEYOND, rgb, smoothstep(0.0, EDGE_ENDS, from_the_edge));
    } else if params.look.z > 0.5 {
        let y = inner.y / MASTER.y;
        // How far the window reaches out on either side, and how much of
        // that the wings take.
        let reach = params.master.x / params.master.z * MASTER.x;
        let out = clamp(reach, WING_OUT, WING_OUT + WING_GIVES);
        let width = out + WING_WIDTH - WING_OUT;
        // From the outer edge inwards, on the side this point lies.
        let on_the_left = at.x < MASTER.x * 0.5;
        let from_the_edge = select(MASTER.x + out - at.x, at.x + out, on_the_left);
        if from_the_edge < width {
            let u = clamp(from_the_edge / width * WING_WIDTH, 0.5, WING_WIDTH - 0.5) / WING_WIDTH;
            if on_the_left {
                rgb = picture(left_wing, vec2<f32>(u, y)).rgb;
            } else {
                rgb = picture(right_wing, vec2<f32>(1.0 - u, y)).rgb;
            }
            if reach > out + 0.5 {
                rgb = mix(BEYOND, rgb, smoothstep(0.0, WING_ENDS, from_the_edge));
            }
        }
    }
    return rgb;
}

// The flame, 0 to 1: two waves that never fall together.
fn flicker(t: f32) -> f32 {
    return clamp(0.6 * sin(TAU * 3.1 * t) + 0.4 * sin(TAU * 7.3 * t + 1.3), 0.0, 1.0);
}

// The invitation: 600 ms up and 600 ms down, once every nine seconds.
fn invitation(t: f32) -> f32 {
    let at = fract((t - params.since.x) / 9.0) * 9.0 - 7.8;
    return smoothstep(0.0, 0.6, at) * (1.0 - smoothstep(0.6, 1.2, at));
}

// How much of the lit painting shows here.
fn light(at: vec2<f32>, t: f32) -> f32 {
    let moves = params.look.y;
    let waves = vec4<f32>(
        1.0,
        flicker(t) * moves,
        sin(TAU * t / 2.4) * moves,
        invitation(t) * moves,
    );
    var dark = 1.0;
    for (var i = 0; i < LIGHTS; i = i + 1) {
        let shape = params.shapes[i];
        let power = clamp(dot(params.powers[i], waves), 0.0, 1.0);
        if power > 0.0 && shape.z > 0.0 {
            let d = length((at / MASTER - shape.xy) / shape.zw);
            dark = dark * (1.0 - power * (1.0 - smoothstep(0.55, 1.0, d)));
        }
    }
    return 1.0 - dark;
}

// How much dust is lit here. A mote fades in and out at the rim of the
// table's middle, so that none is seen to come or go.
fn dust(at: vec2<f32>, t: f32) -> f32 {
    var lit = 0.0;
    for (var i = 0; i < MOTES; i = i + 1) {
        let n = f32(i);
        // Twelve starts that repeat no line: the two steps of a plastic
        // number spread them over the rectangle.
        let start = vec2<f32>(0.7548777 * n + 0.13, 0.5698403 * n + 0.41);
        let along = fract(start + DUST_DRIFT * (0.8 + 0.04 * n) * t / DUST_OVER);
        let mote = DUST_FROM + along * DUST_OVER;
        let size = 3.2 + 0.09 * n;
        let near = 1.0 - smoothstep(0.0, size, distance(at, mote));
        if near > 0.0 {
            let rim = sin(TAU * 0.5 * along.x) * sin(TAU * 0.5 * along.y);
            let glint = 0.75 + 0.25 * sin(TAU * t / (3.0 + 0.4 * n) + n);
            lit = max(lit, 0.25 * near * rim * glint);
        }
    }
    return lit;
}

// Takes the highlights off the brass where letters stand on it. A highlight is
// nearly white, and white made darker is a green spot on brass: the further one
// is taken down, the more it gets the colour of the metal beside it.
fn behind_letters(rgb: vec3<f32>, at: vec2<f32>) -> vec3<f32> {
    var kept = 1.0;
    let bright = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    if bright <= BRASS || params.since.y <= 0.0 {
        return rgb;
    }
    let level = BRASS + (bright - BRASS) * GLEAM;
    let dimmed = level / bright;
    for (var i = 0; i < PLATES; i = i + 1) {
        let plate = params.plates[i];
        if plate.z > 0.0 {
            let turn = params.turns[i];
            let across = at - plate.xy;
            let off = abs(vec2<f32>(dot(across, turn.xy), dot(across, turn.zw))) / plate.zw;
            let inside = 1.0 - smoothstep(vec2<f32>(0.7), vec2<f32>(1.0), off);
            kept = min(kept, mix(1.0, dimmed, inside.x * inside.y * params.since.y));
        }
    }
    let share = (1.0 - kept) / (1.0 - dimmed);
    return mix(rgb, mix(METAL * level, rgb * dimmed, dimmed * dimmed), share);
}

fn painted(at: vec2<f32>, shown: f32) -> vec3<f32> {
    var rgb = room(at);
    if shown > 0.0 {
        let y = clamp(at.y - params.band.x, 0.5, params.band.y - 0.5) / params.band.y;
        let lit = picture(lit_picture, vec2<f32>(at.x / MASTER.x, y));
        rgb = mix(rgb, lit.rgb, lit.a * shown);
    }
    return rgb;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let at = (in.uv - params.master.xy) / params.master.zw * MASTER;
    // The light is soft, so one answer serves every sample of a pixel.
    var shown = 0.0;
    if at.y > params.band.x && at.y < params.band.x + params.band.y
        && at.x >= 0.0 && at.x <= MASTER.x {
        shown = light(at, globals.time)
            * smoothstep(params.band.w, params.band.w + 23.0, at.y);
    }
    var rgb: vec3<f32>;
    if params.look.w > 1.25 {
        // The picture is drawn smaller than it is, and it has no smaller
        // copies of itself: four samples a quarter pixel off the middle keep
        // its fine lines from breaking up.
        let q = params.look.w * 0.25;
        rgb = 0.25 * (
            painted(at + vec2<f32>(-q, -q), shown)
            + painted(at + vec2<f32>(q, -q), shown)
            + painted(at + vec2<f32>(-q, q), shown)
            + painted(at + vec2<f32>(q, q), shown)
        );
    } else {
        rgb = painted(at, shown);
    }
    let over_the_table = at - DUST_FROM;
    if params.look.y * params.band.z > 0.5
        && all(over_the_table > vec2<f32>(0.0)) && all(over_the_table < DUST_OVER) {
        rgb = rgb + DUST_LIGHT * dust(at, globals.time);
    }
    if at.y > params.band.x {
        rgb = behind_letters(rgb, at);
    }
    return vec4<f32>(rgb, params.look.x);
}
