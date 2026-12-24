// The book's paper: the painting itself, the paper laid over ink that fades
// or has not come yet, and the leaves that turn.
//
// One quad over the book. Its first two uses sample the same painting at the
// same points, so paper laid over paper cannot be seen; a leaf is that paper
// again, narrowed about the spine.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct PaperParams {
    // Where the master lies in this node: left, top, width, height, each a
    // share of the node's own size.
    master: vec4<f32>,
    // What is drawn (0 the painting, 1 paper over ink and the leaves), what
    // lies beside the painting (1 the dark), how many of the master's pixels
    // one of the screen covers, and how many leaves fly.
    look: vec4<f32>,
    // How the ink stands: 0 dry, 1 this much of it left, 2 coming in, that
    // many seconds since its first line began. Then the seconds between two
    // lines and the seconds of one.
    ink: vec4<f32>,
    // The leaves, the lowest first: how far each is over.
    leaves: array<vec4<f32>, 5>,
}

@group(1) @binding(0) var<uniform> params: PaperParams;
@group(1) @binding(1) var plate: texture_2d<f32>;
@group(1) @binding(2) var plate_sampler: sampler;

const MASTER: vec2<f32> = vec2<f32>(2720.0, 1536.0);
const BEYOND: vec3<f32> = vec3<f32>(0.004025, 0.002732, 0.002125);
const EDGE_ENDS: f32 = 163.0;

// The written part of both pages, in the master's pixels, a little wider
// than anything that is written there.
const LEFT_FROM: vec2<f32> = vec2<f32>(536.0, 178.0);
const LEFT_TO: vec2<f32> = vec2<f32>(1340.0, 1338.0);
const RIGHT_FROM: vec2<f32> = vec2<f32>(1378.0, 178.0);
const RIGHT_TO: vec2<f32> = vec2<f32>(2196.0, 1338.0);

// The spine, the width of a page, and its top and foot.
const SPINE: f32 = 1359.0;
const PAGE: f32 = 862.0;
const TOP: f32 = 172.0;
const FOOT: f32 = 1344.0;
// So many lines come in one after the other.
const LINES: f32 = 30.0;

fn sampled(at: vec2<f32>) -> vec3<f32> {
    let inner = clamp(at, vec2<f32>(0.5), MASTER - vec2<f32>(0.5));
    return textureSampleLevel(plate, plate_sampler, inner / MASTER, 0.0).rgb;
}

// The painting at a point of the master, as the home draws it: four samples
// where it is drawn smaller than it is.
fn painting(at: vec2<f32>) -> vec3<f32> {
    if params.look.z > 1.25 {
        let q = params.look.z * 0.25;
        return 0.25 * (
            sampled(at + vec2<f32>(-q, -q))
            + sampled(at + vec2<f32>(q, -q))
            + sampled(at + vec2<f32>(-q, q))
            + sampled(at + vec2<f32>(q, q))
        );
    }
    return sampled(at);
}

fn within(at: vec2<f32>, low: vec2<f32>, high: vec2<f32>) -> bool {
    return all(at > low) && all(at < high);
}

// How much of the ink is hidden at a height of the page.
fn hidden(y: f32) -> f32 {
    if params.ink.x < 0.5 {
        return 0.0;
    }
    if params.ink.x < 1.5 {
        return 1.0 - params.ink.y;
    }
    let line = floor(clamp((y - LEFT_FROM.y) / (LEFT_TO.y - LEFT_FROM.y), 0.0, 1.0) * LINES);
    return 1.0 - clamp((params.ink.y - line * params.ink.z) / params.ink.w, 0.0, 1.0);
}

// #d9c9a4, #f6eeda, #fffaf0 and #cbb991 in linear light: the back of a leaf
// from the spine to its free edge.
const BACK_0: vec3<f32> = vec3<f32>(0.6939, 0.5841, 0.3712);
const BACK_1: vec3<f32> = vec3<f32>(0.9216, 0.8550, 0.7011);
const BACK_2: vec3<f32> = vec3<f32>(1.0, 0.9560, 0.8714);
const BACK_3: vec3<f32> = vec3<f32>(0.5972, 0.4851, 0.2831);

fn back(u: f32) -> vec3<f32> {
    if u < 0.35 {
        return mix(BACK_0, BACK_1, smoothstep(0.0, 0.35, u));
    }
    if u < 0.8 {
        return mix(BACK_1, BACK_2, smoothstep(0.35, 0.8, u));
    }
    return mix(BACK_2, BACK_3, smoothstep(0.8, 1.0, u));
}

fn over(under: vec4<f32>, colour: vec3<f32>, a: f32) -> vec4<f32> {
    let alpha = a + under.a * (1.0 - a);
    if alpha <= 0.0 {
        return vec4<f32>(0.0);
    }
    return vec4<f32>((colour * a + under.rgb * under.a * (1.0 - a)) / alpha, alpha);
}

// One leaf and its shadow over what lies below.
fn leaf(below: vec4<f32>, at: vec2<f32>, turned: f32) -> vec4<f32> {
    let angle = 3.1415927 * turned;
    let rise = sin(angle);
    let side = select(-1.0, 1.0, turned < 0.5);
    let height = FOOT - TOP;
    let v = clamp((at.y - TOP) / height, 0.0, 1.0);
    // The lower end runs ahead of the upper one.
    let wide = max(abs(cos(angle)) - side * 0.06 * rise * (v - 0.5), 0.004);
    let u = (at.x - SPINE) * side / PAGE / wide;
    let along = clamp(u, 0.0, 1.0);
    let lift = 0.035 * rise * along * along * height;
    let top = TOP - lift;
    let foot = FOOT - lift * 0.45;
    let pixel = max(params.look.z, 1.0);
    let inside_y = smoothstep(top - pixel, top + pixel, at.y)
        * (1.0 - smoothstep(foot - pixel, foot + pixel, at.y));
    var out = below;
    // The shadow beside the free edge, on the page beneath.
    let beyond = (u - 1.0) * wide / max(0.07 * rise, 0.001);
    if u >= 0.0 && beyond < 1.0 && at.y > TOP && at.y < FOOT {
        let strength = select(0.28, 0.33, turned < 0.5) * rise;
        let soft = 1.0 - smoothstep(0.0, 1.0, max(beyond, 0.0));
        out = over(out, vec3<f32>(0.012, 0.006, 0.002), strength * soft);
    }
    if u < 0.0 || inside_y <= 0.0 {
        return out;
    }
    let edge = pixel / (PAGE * wide);
    // The ink under a leaf that sets out fades with the rest of it.
    let wet = select(0.0, params.ink.y, params.ink.x > 0.5 && params.ink.x < 1.5);
    let cover = (1.0 - wet) * inside_y * (1.0 - smoothstep(1.0 - edge, 1.0 + edge, u));
    if cover <= 0.0 {
        return out;
    }
    var paper: vec3<f32>;
    if turned < 0.5 {
        // Its front is the right page's own paper.
        paper = painting(vec2<f32>(SPINE + along * PAGE, at.y + lift))
            * (1.0 - 0.25 * rise * along);
    } else {
        // Its back is pale while it stands, and takes the tone of the left
        // page all the way down to it.
        let lying = painting(vec2<f32>(SPINE - along * PAGE, at.y + lift));
        paper = mix(lying, back(along) * 0.82, smoothstep(0.05, 1.0, rise));
    }
    let line = smoothstep(1.0 - 5.0 / (PAGE * wide), 1.0 - 1.0 / (PAGE * wide), u);
    paper = mix(paper, vec3<f32>(1.0, 0.98, 0.94), 0.7 * line * min(rise * 3.0, 1.0));
    return over(out, paper, cover);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let at = (in.uv - params.master.xy) / params.master.zw * MASTER;
    if params.look.x < 0.5 {
        var rgb = painting(at);
        if params.look.y > 0.5 {
            let from_the_edge = min(at.x, MASTER.x - at.x);
            rgb = mix(BEYOND, rgb, smoothstep(0.0, EDGE_ENDS, from_the_edge));
        }
        return vec4<f32>(rgb, 1.0);
    }
    var out = vec4<f32>(0.0);
    if within(at, LEFT_FROM, LEFT_TO) || within(at, RIGHT_FROM, RIGHT_TO) {
        let a = hidden(at.y);
        if a > 0.0 {
            out = vec4<f32>(painting(at), a);
        }
    }
    let count = i32(params.look.w);
    for (var i = 0; i < 5; i = i + 1) {
        if i < count {
            out = leaf(out, at, params.leaves[i].x);
        }
    }
    return out;
}
