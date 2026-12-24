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
    // What is drawn (0 the painting, 1 paper over ink and the leaves, 2 the
    // pages' upper edge over the bookmarks), what lies beside the painting
    // (1 the dark), how many of the master's pixels one of the screen covers,
    // and how many leaves fly.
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

// The lamp stands to the right of the book: a leaf past the spine shows its
// back to it.
const LAMP: vec3<f32> = vec3<f32>(1.16, 1.13, 1.07);

// The writing on a leaf in the air: how wide it is, how far from the spine it
// begins, and its ink (`pen::INK` in linear light).
const WRITTEN: f32 = 724.0;
const MARGIN: f32 = 62.0;
const WRITING: vec3<f32> = vec3<f32>(0.0331, 0.0203, 0.0116);

fn chance(n: f32) -> f32 {
    return fract(sin(n * 12.9898) * 43758.547);
}

// Between two edges, each as soft as a pixel is wide.
fn between(x: f32, from_x: f32, to_x: f32, soft: f32) -> f32 {
    return smoothstep(from_x - soft, from_x + soft, x) * (1.0 - smoothstep(to_x - soft, to_x + soft, x));
}

// Words of a line: a soft band with the strokes of letters in it, and the
// band alone where the leaf stands so steep that a stroke is no pixel wide.
fn words(x: f32, y: f32, soft: vec2<f32>, seed: f32) -> f32 {
    let slot = floor(x / 58.0);
    let word = between(x - slot * 58.0, 0.0, 28.0 + 22.0 * chance(slot * 1.3 + seed), soft.x);
    let letter = floor(x / 6.5);
    let tall = select(4.6, 8.0, chance(letter + seed) > 0.74);
    let from_x = 0.6 + 1.8 * chance(letter * 1.7 + seed + 0.3);
    let stroke = between(x - letter * 6.5, from_x, from_x + 2.8, soft.x)
        * between(y, -tall, 4.6, soft.y)
        * (1.0 - smoothstep(1.6, 4.0, soft.x));
    return word * max(0.5 * between(y, -4.6, 4.6, soft.y), stroke);
}

// How much ink lies at a point of a leaf, from the left end of its lines and
// from its top: three headings over a rule, a few lines under each with a
// number at their end, and the page's own number. No page in particular.
fn writing(x: f32, y: f32, soft: vec2<f32>, seed: f32) -> f32 {
    if x < 0.0 || x > WRITTEN {
        return 0.0;
    }
    let middle = x - WRITTEN * 0.5;
    var ink = between(y, 1127.0, 1129.0, soft.y) * between(abs(middle), 18.0, 40.0, soft.x);
    ink = max(ink, between(y, 1120.0, 1136.0, soft.y) * between(abs(middle), -1.0, 4.0, soft.x));
    let part = floor((y - 40.0) / 345.0);
    if part < 0.0 || part > 2.0 {
        return ink;
    }
    let own = seed + part * 17.0;
    let down = y - 40.0 - part * 345.0;
    ink = max(ink, words(x, down - 18.0, soft, own) * between(x, 0.0, 130.0 + 90.0 * chance(own), soft.x));
    ink = max(ink, 0.5 * between(down, 41.0, 42.5, soft.y));
    let row = floor((down - 56.0) / 62.0);
    if row >= 0.0 && row < 4.0 {
        let line = own + row * 5.0 + 3.0;
        let filled = max(
            between(x, 0.0, 120.0 + 200.0 * chance(line), soft.x),
            between(x, WRITTEN - 40.0 - 40.0 * chance(line + 1.0), WRITTEN, soft.x),
        );
        ink = max(ink, filled * words(x, down - 90.0 - row * 62.0, soft, line));
    }
    return ink;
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
    // The whole page is on it, from its head to its foot and out to its edge.
    let down = TOP + (at.y - top) / (foot - top) * height;
    let reach = along * PAGE * (1.0 - 0.05 * smoothstep(0.0, 0.5, rise));
    var paper: vec3<f32>;
    var x: f32;
    if turned < 0.5 {
        // Its front is the right page's own paper, turning from the lamp.
        paper = painting(vec2<f32>(SPINE + reach, down))
            * (1.0 - 0.25 * rise * along);
        x = along * PAGE - MARGIN;
    } else {
        // Its back is the left page's: brighter while the lamp shines on it,
        // and that page to the last pixel once it lies down.
        let curl = 0.20 * (1.0 - along) * (1.0 - along) + 0.08 * smoothstep(0.8, 1.0, along);
        paper = painting(vec2<f32>(SPINE - reach, down))
            * mix(vec3<f32>(1.0), LAMP * (1.0 - curl), rise);
        x = MARGIN + WRITTEN - along * PAGE;
    }
    // Something is written on it, too faint and too brief to be read. The
    // pages it leaves and comes to are bare then, and so it is there.
    let soft = vec2<f32>(0.8 * pixel / wide, 0.8 * pixel);
    let ink = writing(x, down - TOP, soft, select(41.0, 7.0, turned < 0.5));
    paper = mix(paper, WRITING, 0.5 * ink * smoothstep(0.1, 0.55, rise));
    let line = smoothstep(1.0 - 5.0 / (PAGE * wide), 1.0 - 1.0 / (PAGE * wide), u);
    paper = mix(paper, vec3<f32>(1.0, 0.88, 0.66), 0.5 * line * min(rise * 3.0, 1.0));
    return over(out, paper, cover);
}

// The band in which the pages' upper edge runs, and the pages' own width in
// it: the brass corners beside them are as bright as paper and are left out.
const EDGE_FROM: f32 = 132.0;
const EDGE_TO: f32 = 214.0;
const EDGE_LEFT: vec2<f32> = vec2<f32>(556.0, 1338.0);
const EDGE_RIGHT: vec2<f32> = vec2<f32>(1382.0, 2176.0);

// How much of a point of the painting is paper: the pages are far brighter
// than the leather and the wood above them, also in the gutter's shade.
fn papery(at: vec2<f32>) -> f32 {
    let rgb = painting(at);
    return smoothstep(0.12, 0.22, dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722)));
}

// The pages' upper edge once more, over the bookmarks: they come out from
// behind the paper, so the paper is drawn again where it is painted, and
// just above it the shade it throws on what lies behind.
fn edge(at: vec2<f32>) -> vec4<f32> {
    let on_a_page = (at.x > EDGE_LEFT.x && at.x < EDGE_LEFT.y)
        || (at.x > EDGE_RIGHT.x && at.x < EDGE_RIGHT.y);
    if !on_a_page || at.y < EDGE_FROM || at.y > EDGE_TO {
        return vec4<f32>(0.0);
    }
    // Paper only where paper goes on below: the cover's pale stitching
    // beside a page is as light as paper, but only a few rows high.
    let paper = min(papery(at), papery(at + vec2<f32>(0.0, 6.0)));
    // The lamp stands to the right: the shade falls a little to the left.
    let shade = max(
        papery(at + vec2<f32>(1.5, 4.0)),
        0.55 * papery(at + vec2<f32>(3.0, 9.0)),
    );
    let under = vec4<f32>(0.012, 0.006, 0.002, 0.42 * shade * (1.0 - paper));
    return over(under, painting(at), paper);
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
    if params.look.x > 1.5 {
        return edge(at);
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
