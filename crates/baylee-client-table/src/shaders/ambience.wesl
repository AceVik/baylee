// The moving ground the lobby and the loading screen sit on.
//
// Ornament, and therefore arithmetic: `docs/legal.md` §2 is the reason there
// is no picture here. Everything below is value noise over a drifting domain,
// which borrows nothing from anyone and costs one pass over the node. The
// noise itself is `shaders/noise.wesl`, shared with the cloth under the hand
// — two surfaces that grained differently would be two authors.
//
// Three layers, in the order they read: a slow warped field that gives the
// surface its clouds, a set of thin bands lensed by that same field (the
// "aurora", which is what actually reads as motion), and a vignette that
// keeps the middle of the screen the brightest thing on it so text stays
// legible on top. `params.energy` scales the second and third; at 0 the
// surface is still there and simply stops moving, which is what
// `Preferences::reduce_motion` asks for.

import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import baylee_client_table::shaders::noise::{noise2, hash2};

struct AmbienceParams {
    /// The ground, and what the bands are drawn in.
    low: vec4<f32>,
    high: vec4<f32>,
    /// How far the bands travel and how bright they get. 0 stills the whole
    /// surface without flattening it.
    energy: f32,
    /// Separates two surfaces on screen at once, so the loading panel does
    /// not repeat the backdrop behind it pixel for pixel.
    seed: f32,
    /// The node's aspect, so the field is not stretched on a wide window.
    aspect: f32,
    /// Padding to the 16-byte boundary a uniform needs.
    pad: f32,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: AmbienceParams;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let t = globals.time * params.energy;
    if params.pad > 1.5 {
        // Gentle, continuously flowing silk-aurora backdrop for the top
        // navigation bar (`pad = 2.0`) and the seated-at-table strip (`pad = 2.5`),
        // sharing screen-space vertical coordinates so both bars read as one
        // continuous surface ("wie aus einem Guss").
        let sx = in.uv.x * 4.5 + params.seed;
        let sy = in.position.y * 0.004;
        let wave1 = 0.5 + 0.5 * sin(sx + sy * 2.0 - t * 0.36);
        let wave2 = 0.5 + 0.5 * cos(sx * 1.4 - sy * 1.5 + t * 0.24);
        let flow = smoothstep(0.15, 0.85, wave1 * 0.6 + wave2 * 0.4);
        let top_glow = (1.0 - smoothstep(0.0, 0.65, in.uv.y)) * 0.14;
        let rim = smoothstep(0.82, 1.0, in.uv.y) * (0.08 + 0.06 * wave1);
        let grain = (hash2(floor(in.position.xy)) - 0.5) * 0.003;
        let rgb = mix(params.low.rgb, params.high.rgb, flow * 0.38 + top_glow + rim) + grain;
        return vec4<f32>(rgb, params.low.a);
    }
    if params.pad > 0.5 {
        // A low-contrast moving satin band. Shared by all primary controls.
        let ribbon = 0.5 + 0.5 * sin(in.uv.x * 5.0 + in.uv.y * 1.5 - t * 0.42);
        let sheen = pow(ribbon, 8.0) * 0.12;
        let grain = (hash2(floor(in.position.xy)) - 0.5) * 0.003;
        return vec4<f32>(mix(params.low.rgb, params.high.rgb, sheen) + grain, params.low.a);
    }
    // Aspect-corrected so a circle stays a circle on a 21:9 monitor.
    var uv = in.uv * vec2<f32>(params.aspect, 1.0) + vec2<f32>(params.seed, params.seed * 0.7);

    // Three smooth noise samples instead of twelve octaves over the entire screen.
    // The field, warped by a slower copy of itself. Domain warping is what
    // stops fbm from reading as fog and starts it reading as current.
    let warp = vec2<f32>(
        noise2(uv * 1.6 + vec2<f32>(t * 0.05, t * -0.03)),
        noise2(uv * 1.6 + vec2<f32>(-t * 0.04, t * 0.06) + 4.0),
    );
    let field = noise2(uv * 2.2 + warp * 1.4 + vec2<f32>(0.0, t * 0.02));

    // Bands, lensed through the same warp so they bend with the field
    // instead of sliding across it.
    let ribbon = sin((uv.y * 6.0 + warp.x * 3.0 - t * 0.35) * 3.14159);
    let bands = pow(max(ribbon, 0.0), 6.0) * (0.35 + 0.65 * field) * params.energy;

    // Brightest in the middle, so whatever is written on top keeps its
    // contrast at the edges of a wide window.
    let centred = (in.uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(params.aspect, 1.0);
    let vignette = 1.0 - smoothstep(0.15, 0.95, length(centred));

    // A hint of the accent, not a wash of it. The first version mixed more
    // than half way and the sign-in panel sat on a wall of teal: this is the
    // ground *behind* a form somebody is reading, and the brightest thing on
    // the screen has to stay the thing they are typing into.
    let base = mix(params.low.rgb, params.high.rgb, field * 0.22 + 0.025);
    let lit = base + params.high.rgb * bands * 0.20;
    // Sparse motes and fine grain echo the felt and champagne table bevels.
    // One procedural pass, no textures or per-particle entities; t freezes
    // with reduced motion and the ornament cannot intercept an input.
    let cells = uv * 42.0 + vec2<f32>(t * 0.07, -t * 0.12);
    let cell = floor(cells);
    let seed = hash2(cell);
    let point = fract(cells) - vec2<f32>(seed, fract(seed * 7.3));
    let mote = (1.0 - smoothstep(0.015, 0.065, length(point))) * step(0.985, seed);
    let grain = (hash2(floor(in.position.xy)) - 0.5) * 0.004;
    let rgb = lit * (0.65 + 0.35 * vignette) + params.high.rgb * mote * 0.22 + grain;
    return vec4<f32>(rgb, params.low.a);
}
