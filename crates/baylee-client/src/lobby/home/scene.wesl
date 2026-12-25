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
import baylee_client::lobby::home::painting::{MASTER, BRASS, GLEAM, DUST_LIGHT, waves, falls, dust, brightness, kept_on, taken_down, on_the_ribbon, ribbon_uv, dyed};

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
    // how much of the words is there, and how far the flame leans.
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
    // The colour of the book's ribbon, and how much of it is there.
    ribbon: vec4<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: HomeParams;
@group(1) @binding(1) var master_picture: texture_2d<f32>;
@group(1) @binding(2) var picture_sampler: sampler;
@group(1) @binding(3) var lit_picture: texture_2d<f32>;
@group(1) @binding(4) var left_wing: texture_2d<f32>;
@group(1) @binding(5) var right_wing: texture_2d<f32>;
@group(1) @binding(6) var shapes: texture_2d<f32>;

// What the wings cover of the master.
const WING_OUT: f32 = 432.0;
const WING_WIDTH: f32 = 572.0;
// Screens sold as 21:9 are up to 2.39 times as wide as high, a little more
// than the painting: the wings give way this far, and where even that does
// not reach they end in the dark over this width.
const WING_GIVES: f32 = 60.0;
const WING_ENDS: f32 = 170.0;
// The flame's foot, its height, and how far beside it nothing moves.
const FLAME: vec4<f32> = vec4<f32>(1649.0, 1243.0, 40.0, 38.0);
// The width over which a painting without wings ends in the dark.
const EDGE_ENDS: f32 = 163.0;
// #0d0907 in linear light: what stands beyond the wings.
const BEYOND: vec3<f32> = vec3<f32>(0.004025, 0.002732, 0.002125);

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

// How much of the lit painting shows here.
fn light(at: vec2<f32>, t: f32) -> f32 {
    let now = waves(t, params.look.y, params.since.x);
    var dark = 1.0;
    for (var i = 0; i < LIGHTS; i = i + 1) {
        dark = dark * (1.0 - falls(params.shapes[i], params.powers[i], now, at / MASTER));
    }
    return 1.0 - dark;
}

// Takes the highlights off the brass where letters stand on it.
fn behind_letters(rgb: vec3<f32>, at: vec2<f32>) -> vec3<f32> {
    let bright = brightness(rgb);
    if bright <= BRASS || params.since.y <= 0.0 {
        return rgb;
    }
    let dimmed = (BRASS + (bright - BRASS) * GLEAM) / bright;
    var kept = 1.0;
    for (var i = 0; i < PLATES; i = i + 1) {
        kept = min(kept, kept_on(params.plates[i], params.turns[i], dimmed, params.since.y, at));
    }
    return taken_down(rgb, bright, kept);
}

// The lantern's flame in the wind of a hand: where its picture comes from at
// this point. It stands on its foot, sways a little by itself, and the glass
// round it keeps still.
fn bent(at: vec2<f32>) -> vec2<f32> {
    let up = (FLAME.y - at.y) / FLAME.z;
    let aside = abs(at.x - FLAME.x);
    if params.band.z < 0.5 || up <= 0.0 || up >= 1.3 || aside >= FLAME.w {
        return at;
    }
    let t = globals.time;
    let sways = 0.03 * sin(2.3 * t) + 0.02 * sin(5.9 * t + 0.8);
    let lean = params.since.z + params.look.y * sways;
    let much = (1.0 - smoothstep(5.0, FLAME.w, aside)) * (1.0 - smoothstep(1.1, 1.3, up));
    return at - vec2<f32>(lean * up * up * FLAME.z * much, 0.0);
}

fn painted(on_the_glass: vec2<f32>, shown: f32) -> vec3<f32> {
    let at = bent(on_the_glass);
    var rgb = room(at);
    if shown > 0.0 {
        let y = clamp(at.y - params.band.x, 0.5, params.band.y - 0.5) / params.band.y;
        let lit = picture(lit_picture, vec2<f32>(at.x / MASTER.x, y));
        rgb = mix(rgb, lit.rgb, lit.a * shown);
    }
    if params.ribbon.w > 0.0 && on_the_ribbon(at) {
        rgb = dyed(rgb, params.ribbon.rgb, params.ribbon.w * picture(shapes, ribbon_uv(at)).r);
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
    if params.look.y * params.band.z > 0.5 {
        rgb = rgb + DUST_LIGHT * dust(at, globals.time);
    }
    if at.y > params.band.x {
        rgb = behind_letters(rgb, at);
    }
    return vec4<f32>(rgb, params.look.x);
}
