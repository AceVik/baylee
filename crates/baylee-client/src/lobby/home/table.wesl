// The things on the round table, lifted off it.
//
// One quad over the table's strip of the painting, drawn over it and only
// while a thing moves or shows its news. Every colour is the painting's own,
// taken from where the thing lies in it; the layers add only their outlines.
// So a thing at rest here and the same thing in the painting below are one
// picture, and nothing is seen when the one takes over from the other.
import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import baylee_client::lobby::home::painting::{MASTER, ATLAS, ROOM, BRASS, GLEAM, DUST_LIGHT, waves, falls, dust, brightness, kept_on, taken_down, on_the_ribbon, ribbon_uv, dyed};

const LIGHTS: i32 = 10;
const PLATES: i32 = 3;
const LAYERS: i32 = 7;
// The cards' place among the layers: they come out of the box, which keeps
// its painted ones, and leave no hole in the table.
const CARDS: i32 = 3;

struct Layer {
    // The matrix that leads from where it is back to where it lies, by rows.
    back: vec4<f32>,
    // Its foot, and how far it has moved.
    foot: vec4<f32>,
    // Where it lies in the master: left, top, width, height.
    area: vec4<f32>,
    // Where its shape stands in the atlas, how much of the painting it takes
    // the place of, and how much of it is there.
    shape: vec4<f32>,
    // Its shadow: how far off, how soft, how dark.
    shadow: vec4<f32>,
    // The light that runs over it and the one that stands on it: where, in
    // shares of its width, and how strong.
    shine: vec4<f32>,
    // The part that shines: its middle and its radii.
    metal: vec4<f32>,
    // How grey it is, how much of the keys' line is there, and the wave
    // through it: how far it has run and how high it is.
    mood: vec4<f32>,
    // How much of its news it shows, and its turn in the row of those.
    news: vec4<f32>,
}

struct TableParams {
    // Where the master lies in this quad: left, top, width, height, each a
    // share of the quad's own size.
    master: vec4<f32>,
    // The strip of the master with the things in it: its first row and its
    // height; how many of the master's pixels one of the screen covers.
    strip: vec4<f32>,
    // Presence, whether anything may move by itself, how much of the words
    // is there, and whether dust hangs over the table.
    look: vec4<f32>,
    // The lights, as the painting below has them.
    shapes: array<vec4<f32>, 10>,
    powers: array<vec4<f32>, 10>,
    since: vec4<f32>,
    plates: array<vec4<f32>, 3>,
    turns: array<vec4<f32>, 3>,
    // The lit painting's first row and its height.
    band: vec4<f32>,
    // The colour of the book's ribbon, and how much of it is there.
    ribbon: vec4<f32>,
    layers: array<Layer, 7>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: TableParams;
@group(1) @binding(1) var master_picture: texture_2d<f32>;
@group(1) @binding(2) var picture_sampler: sampler;
@group(1) @binding(3) var lit_picture: texture_2d<f32>;
@group(1) @binding(4) var bare_table: texture_2d<f32>;
@group(1) @binding(5) var shapes: texture_2d<f32>;
@group(1) @binding(6) var soft_shapes: texture_2d<f32>;

// How many steps a pixel of distance to the edge is.
const STEPS: f32 = 4.0;
// The shadow's colour, a dark brown.
const SHADOW: vec3<f32> = vec3<f32>(0.0037, 0.0018, 0.0006);
// The light that runs over metal: its colour, the direction it runs in, and
// half its width.
const SHINE: vec3<f32> = vec3<f32>(1.0, 0.838, 0.515);
const ACROSS: vec2<f32> = vec2<f32>(0.8762, 0.4819);
const WIDTH: f32 = 38.0;
// The line round what the keys are on: how far from the edge, and its
// colour, a hot brass.
const LINE_OFF: f32 = 3.0;
const LINE: vec3<f32> = vec3<f32>(1.0, 0.922, 0.689);

fn picture(t: texture_2d<f32>, uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(t, picture_sampler, uv, 0.0);
}

// Where a point of the master lies in the atlas, seen as this layer's; the
// room round the shape is all that can be read there.
fn in_the_atlas(i: i32, at: vec2<f32>) -> vec2<f32> {
    let layer = params.layers[i];
    let inside = clamp(at - layer.area.xy, vec2<f32>(1.0 - ROOM), layer.area.zw + ROOM - 1.0);
    return (layer.shape.xy + ROOM + inside) / ATLAS;
}

fn near_it(i: i32, at: vec2<f32>, room: f32) -> bool {
    let area = params.layers[i].area;
    return all(at > area.xy - room) && all(at < area.xy + area.zw + room);
}

// How much of a layer is at this point of the master.
fn there(i: i32, at: vec2<f32>) -> f32 {
    if !near_it(i, at, 0.0) {
        return 0.0;
    }
    var much = picture(shapes, in_the_atlas(i, at)).r;
    if i == CARDS {
        // The fan's lowest rows go into the box.
        let low = params.layers[i].area.y + params.layers[i].area.w;
        much = much * smoothstep(0.0, 14.0, low - at.y);
    }
    return much;
}

// How far this point lies outside the layer's edge, in the master's pixels.
fn off_the_edge(i: i32, at: vec2<f32>) -> f32 {
    return (picture(soft_shapes, in_the_atlas(i, at)).b * 255.0 - 128.0) / STEPS;
}

// The painting at a point of the master, as it is drawn below: its light, its
// dust, and no highlight behind letters.
fn painted(at: vec2<f32>, shown: f32) -> vec3<f32> {
    let inner = clamp(at, vec2<f32>(0.5), MASTER - vec2<f32>(0.5));
    var rgb = picture(master_picture, inner / MASTER).rgb;
    if shown > 0.0 {
        let y = clamp(inner.y - params.band.x, 0.5, params.band.y - 0.5) / params.band.y;
        let lit = picture(lit_picture, vec2<f32>(inner.x / MASTER.x, y));
        rgb = mix(rgb, lit.rgb, lit.a * shown * step(params.band.x, inner.y));
    }
    if params.ribbon.w > 0.0 && on_the_ribbon(inner) {
        rgb = dyed(rgb, params.ribbon.rgb, params.ribbon.w * picture(shapes, ribbon_uv(inner)).r);
    }
    let bright = brightness(rgb);
    if bright > BRASS && params.look.z > 0.0 {
        let dimmed = (BRASS + (bright - BRASS) * GLEAM) / bright;
        var kept = 1.0;
        for (var i = 0; i < PLATES; i = i + 1) {
            kept = min(kept, kept_on(params.plates[i], params.turns[i], dimmed, params.look.z, inner));
        }
        rgb = taken_down(rgb, bright, kept);
    }
    return rgb;
}

// A soft band of light across the layer, its middle at this share of the
// width.
fn band_of(i: i32, at: vec2<f32>, middle: f32) -> f32 {
    let metal = params.layers[i].metal;
    let span = metal.z * 2.0 * ACROSS.x + metal.w * 2.0 * ACROSS.y;
    let off = (dot(at - metal.xy, ACROSS) - (middle - 0.5) * span) / WIDTH;
    return exp(-0.5 * off * off);
}

// What the lights that run and stand on a layer add to its colour.
fn shining(i: i32, rgb: vec3<f32>, at: vec2<f32>) -> vec3<f32> {
    let layer = params.layers[i];
    if layer.metal.z <= 0.0 {
        return rgb;
    }
    let off = length((at - layer.metal.xy) / layer.metal.zw);
    if off >= 1.0 {
        return rgb;
    }
    var much = layer.shine.y * band_of(i, at, layer.shine.x)
        + layer.shine.w * band_of(i, at, layer.shine.z);
    if layer.news.x > 0.0 {
        // Once every six seconds, one thing after the other.
        let run = fract(globals.time / 6.0 + layer.news.y) * 6.0 / 0.9;
        if run < 1.0 {
            much = much + 0.8 * layer.news.x * sin(3.1415927 * run)
                * band_of(i, at, mix(-0.25, 1.25, run));
        }
    }
    much = much * (1.0 - smoothstep(0.7, 1.0, off));
    // Bright metal takes more of it than the wood and the ink beside it.
    let bright = sqrt(brightness(rgb));
    return rgb * (1.0 + 1.1 * much) + SHINE * (0.34 * much * bright * bright);
}

// The strip at one point of the master: the things that moved, over the bare
// table where they lay, with everything that lies on them. The colour is
// multiplied by how much of it there is.
fn moved(at: vec2<f32>, shown: f32) -> vec4<f32> {
    var rgb = vec3<f32>(0.0);
    var much = 0.0;
    var over = 0.0;
    for (var i = 0; i < LAYERS; i = i + 1) {
        let layer = params.layers[i];
        if layer.shape.z > 0.0 && i != CARDS && near_it(i, at, ROOM - 2.0) {
            let hole = 1.0 - smoothstep(1.0, 3.0, off_the_edge(i, at));
            much = max(much, hole);
            over = max(over, layer.shape.z * step(0.002, hole));
        }
    }
    if much > 0.0 {
        let y = clamp(at.y - params.strip.x, 0.5, params.strip.y - 0.5) / params.strip.y;
        rgb = picture(bare_table, vec2<f32>(at.x / MASTER.x, y)).rgb * (1.0 + 0.5 * shown) * much;
    }
    for (var i = 0; i < LAYERS; i = i + 1) {
        let layer = params.layers[i];
        if layer.shape.z <= 0.0 {
            if much > 0.0 && i != CARDS {
                // It lies still, on or under one that moved.
                let here = there(i, at);
                if here > 0.0 {
                    rgb = rgb * (1.0 - here) + painted(at, shown) * here * much;
                }
            }
            continue;
        }
        let cast_from = at - layer.shadow.xy;
        if layer.shadow.w > 0.0 && near_it(i, cast_from, ROOM - 2.0) {
            let soft = picture(soft_shapes, in_the_atlas(i, cast_from));
            let dark = mix(soft.r, soft.g, layer.shadow.z) * layer.shadow.w * layer.shape.w;
            rgb = rgb * (1.0 - dark) + SHADOW * dark;
            much = much * (1.0 - dark) + dark;
            over = max(over, layer.shape.z * step(0.002, dark));
        }
        let off = at - layer.foot.xy - layer.foot.zw;
        var spot = layer.foot.xy + vec2<f32>(dot(layer.back.xy, off), dot(layer.back.zw, off));
        if layer.mood.w > 0.0 {
            let along = (spot.x - layer.area.x) / layer.area.z;
            let hump = (along - mix(-0.5, 1.5, layer.mood.z)) / 0.16;
            spot.y = spot.y + layer.mood.w * exp(-hump * hump);
        }
        // What the picture's lower edge cuts off goes on as it ends.
        spot.y = min(spot.y, MASTER.y - 0.6);
        let here = there(i, spot) * layer.shape.w;
        if here > 0.0 {
            var c = painted(spot, shown);
            c = shining(i, c, spot);
            c = mix(c, vec3<f32>(brightness(c) * 0.8), layer.mood.x);
            rgb = rgb * (1.0 - here) + c * here;
            much = much * (1.0 - here) + here;
            over = max(over, layer.shape.z);
        }
    }
    // The line round what the keys are on lies over all of them.
    let fine = max(params.strip.z, 0.5);
    for (var i = 0; i < LAYERS; i = i + 1) {
        let layer = params.layers[i];
        if layer.mood.y <= 0.0 || i == CARDS {
            continue;
        }
        let off = at - layer.foot.xy - layer.foot.zw;
        let spot = layer.foot.xy + vec2<f32>(dot(layer.back.xy, off), dot(layer.back.zw, off));
        if near_it(i, spot, ROOM - 2.0) {
            let edge = off_the_edge(i, spot) - LINE_OFF;
            let line = layer.mood.y * smoothstep(-0.6 * fine, 0.6 * fine, edge)
                * (1.0 - smoothstep(1.6 * fine, 2.8 * fine, edge));
            rgb = rgb * (1.0 - line) + LINE * line;
            much = much * (1.0 - line) + line;
            over = max(over, step(0.002, line));
        }
    }
    return vec4<f32>(rgb, much) * over;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let at = (in.uv - params.master.xy) / params.master.zw * MASTER;
    // Most of the strip is no thing's that moved.
    var any_near = false;
    for (var i = 0; i < LAYERS; i = i + 1) {
        any_near = any_near
            || (params.layers[i].shape.z > 0.0 && near_it(i, at, 2.0 * ROOM));
    }
    if !any_near {
        return vec4<f32>(0.0);
    }
    let now = waves(globals.time, params.look.y, params.since.x);
    var dark = 1.0;
    for (var i = 0; i < LIGHTS; i = i + 1) {
        dark = dark * (1.0 - falls(params.shapes[i], params.powers[i], now, at / MASTER));
    }
    let shown = 1.0 - dark;
    var found: vec4<f32>;
    if params.strip.z > 1.25 {
        // As the painting below is read, so that both are equally sharp.
        let q = params.strip.z * 0.25;
        found = 0.25 * (
            moved(at + vec2<f32>(-q, -q), shown)
            + moved(at + vec2<f32>(q, -q), shown)
            + moved(at + vec2<f32>(-q, q), shown)
            + moved(at + vec2<f32>(q, q), shown)
        );
    } else {
        found = moved(at, shown);
    }
    if found.a <= 0.001 {
        return vec4<f32>(0.0);
    }
    var rgb = found.rgb / found.a;
    if params.look.y * params.look.w > 0.5 {
        rgb = rgb + DUST_LIGHT * dust(at, globals.time);
    }
    return vec4<f32>(rgb, found.a * params.look.x);
}
