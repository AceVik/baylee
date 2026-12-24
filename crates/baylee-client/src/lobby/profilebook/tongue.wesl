// A bookmark: a tongue of leather sewn to a leaf, or of cloth in the league's
// colour for the open chapter.
//
// One quad a little larger than the tongue, so that its shadow has room. The
// tongue is rounded at its free end and runs out of the quad at the other,
// where the page lies over it: that edge is not this shader's, the paper is
// drawn over it again (`leaf.wesl`, `edge`).
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct TongueParams {
    // Its colour in linear light, and whether it is the open one's cloth.
    colour: vec4<f32>,
    // The thread of its seam.
    thread: vec4<f32>,
    // A number of its own for the grain, how many pixels a point is, and how
    // much of the quad's height is seen before the page covers it.
    look: vec4<f32>,
}

@group(1) @binding(0) var<uniform> params: TongueParams;

// The lamp stands to the right of the book and a little above.
const LAMP: vec2<f32> = vec2<f32>(0.55, -0.835);

fn chance(at: vec2<f32>) -> f32 {
    return fract(sin(dot(at, vec2<f32>(12.9898, 78.233))) * 43758.547);
}

// Soft spots as wide as one step.
fn spots(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let f = fract(at);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(chance(cell), chance(cell + vec2<f32>(1.0, 0.0)), u.x),
        mix(chance(cell + vec2<f32>(0.0, 1.0)), chance(cell + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

// Where a point lies from the tongue's rounded corner: right of the corner's
// middle, and above it. Both below zero in the tongue's flat part.
fn corner(p: vec2<f32>, middle: f32, half: f32, top: f32, round: f32) -> vec2<f32> {
    return vec2<f32>(abs(p.x - middle) - (half - round), top + round - p.y);
}

// How far outside the tongue a point is (inside: below zero).
fn outside(q: vec2<f32>, round: f32) -> f32 {
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - round;
}

fn over(under: vec4<f32>, colour: vec3<f32>, a: f32) -> vec4<f32> {
    let alpha = a + under.a * (1.0 - a);
    if alpha <= 0.0 {
        return vec4<f32>(0.0);
    }
    return vec4<f32>((colour * a + under.rgb * under.a * (1.0 - a)) / alpha, alpha);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let pt = max(params.look.y, 0.25);
    let p = in.uv * in.size;
    let rim = 5.0 * pt;
    let middle = in.size.x * 0.5;
    let half = max(middle - rim, pt);
    let round = min(10.0 * pt, half * 0.5);
    let q = corner(p, middle, half, rim, round);
    let d = outside(q, round);

    // Its shadow on the leather behind: it lies nearly flat, so the shadow
    // is short, and falls away from the lamp.
    let thrown = p - vec2<f32>(-1.3, 1.9) * pt;
    let shadow = outside(corner(thrown, middle, half, rim, round), round);
    let dark = 0.55 * (1.0 - smoothstep(-1.2 * pt, 3.6 * pt, shadow));
    let under = vec4<f32>(0.010, 0.005, 0.002, dark);

    let cover = 1.0 - smoothstep(-0.75, 0.75, d);
    if cover <= 0.0 {
        return under;
    }

    let cloth = params.colour.a > 0.5;
    let seed = params.look.x;
    let at = p / pt;
    // Grain: fine pores and broader stains for leather, a weave for cloth.
    var grain = 0.24 * (spots(at * 0.2 + seed) - 0.5);
    if cloth {
        grain += 0.05 * sin(at.x * 4.4) * sin(at.y * 4.4) + 0.05 * (spots(at * vec2<f32>(0.5, 3.0) + seed) - 0.5);
    } else {
        grain += 0.26 * (spots(at * 1.4 + seed * 3.0) - 0.5) + 0.10 * (spots(at * 3.1 + seed * 5.0) - 0.5);
    }
    var rgb = params.colour.rgb * (1.0 + grain);

    // Brighter at its free end, which the lamp reaches, and darker towards
    // the page.
    let seen = max(params.look.z * in.size.y - rim, pt);
    let down = clamp((p.y - rim) / seen, 0.0, 1.0);
    rgb *= mix(1.30, 0.66, down);
    if cloth {
        // A sheen across satin.
        rgb *= 1.0 + 0.16 * (1.0 - smoothstep(0.0, 0.55, abs(down - 0.36)));
    }

    // Its thickness: the edge towards the lamp is lit, the other in shade.
    let inside = -d;
    let slope = normalize(vec2<f32>(sign(p.x - middle) * max(q.x, 0.0), -max(q.y, 0.0)) + vec2<f32>(0.00001, 0.0));
    let band = 1.0 - smoothstep(0.0, 2.4 * pt, inside);
    let lit = dot(slope, LAMP);
    rgb += params.colour.rgb * 1.3 * band * max(lit, 0.0);
    rgb *= 1.0 - 0.6 * band * max(-lit, 0.0);
    // Burnished towards its edge.
    rgb *= mix(0.72, 1.0, smoothstep(0.0, 3.6 * pt, inside));

    // The seam: a groove pressed in, and stitch after stitch along it.
    let seam = 4.6 * pt;
    let groove = 1.0 - smoothstep(0.35 * pt, 1.1 * pt, abs(inside - seam));
    rgb *= 1.0 - 0.34 * groove;
    let inner = max(round - seam, 0.5 * pt);
    var along = abs(p.x - middle);
    if q.y <= 0.0 {
        along = half - round + 1.5708 * inner - q.y;
    } else if q.x > 0.0 {
        along = half - round + atan2(q.x, q.y) * inner;
    }
    let step = 6.4 * pt;
    let phase = fract(along / step + 0.3);
    let stitch = smoothstep(0.0, 0.08, phase) * (1.0 - smoothstep(0.56, 0.64, phase));
    let thread = stitch * (1.0 - smoothstep(0.25 * pt, 0.62 * pt, abs(inside - seam)));
    rgb = mix(rgb, params.thread.rgb * (0.85 + 0.3 * (1.0 - phase)), thread * params.thread.a);

    return over(under, rgb, cover);
}
