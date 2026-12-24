// The wish for the new year in letters of the countdown frame's gold: a soft
// gradient, edges that catch the light from above, a thin dark line around
// them and a glow. A light runs along the line and leaves the letters behind
// it.
//
// The mask is the line as the client laid it out (`client_core::season::
// gilding`): red the letters, green what is close to them, blue what is
// around them.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct WishParams {
    // The node's width and height and what it has around the line, all in
    // heights of a letter.
    form: vec4<f32>,
    // How much of it is there, how far it is written (0 to 1), and where a
    // gleam is on its way over it (0 to 1, or less than 0 for none).
    look: vec4<f32>,
}

@group(1) @binding(0) var<uniform> params: WishParams;
@group(1) @binding(1) var mask: texture_2d<f32>;
@group(1) @binding(2) var mask_sampler: sampler;

// The golds of the frame, in linear light.
const PALE: vec3<f32> = vec3<f32>(1.0, 0.86, 0.53);
const GOLD: vec3<f32> = vec3<f32>(0.80, 0.46, 0.115);
const DEEP: vec3<f32> = vec3<f32>(0.40, 0.165, 0.028);
const SHINE: vec3<f32> = vec3<f32>(1.0, 0.95, 0.80);
const LINE: vec3<f32> = vec3<f32>(0.018, 0.007, 0.002);
const GLOW: vec3<f32> = vec3<f32>(1.0, 0.52, 0.14);

fn read(at: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(mask, mask_sampler, at, 0.0).rgb;
}

fn bell(x: f32) -> f32 {
    return exp(-x * x);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let size = params.form.xy;
    let around = params.form.z;
    let at = in.uv * size;
    let here = read(in.uv);
    let one = vec2<f32>(0.022) / size;
    // How the letters' edges slope, as if they were raised.
    let slope = vec2<f32>(
        read(in.uv + vec2<f32>(one.x, 0.0)).g - read(in.uv - vec2<f32>(one.x, 0.0)).g,
        read(in.uv + vec2<f32>(0.0, one.y)).g - read(in.uv - vec2<f32>(0.0, one.y)).g,
    );
    let raised = dot(slope, vec2<f32>(0.42, 0.90));

    // Pale at the top of the letters, gold in their middle, deep at the foot.
    let v = clamp((at.y - around) / max(size.y - 2.0 * around, 0.01), 0.0, 1.0);
    var gold = mix(PALE, GOLD, smoothstep(0.22, 0.58, v));
    gold = mix(gold, DEEP, smoothstep(0.60, 0.98, v) * 0.75);
    gold = mix(gold, SHINE, clamp(raised * 2.6, 0.0, 0.85));
    gold = gold * (1.0 - clamp(-raised * 2.2, 0.0, 0.70));

    // The dark line lies a little lower than the letters: they stand out.
    let below = read(in.uv - vec2<f32>(0.0, 0.028 / size.y)).g;
    let line = smoothstep(0.03, 0.30, max(here.g, below)) * 0.92;

    // What the light has passed is there.
    let soft = 0.45;
    let head = mix(around - soft, size.x - around + soft, params.look.y);
    let writes = step(params.look.y, 0.999);
    let there = max(1.0 - smoothstep(head - soft, head + 0.05, at.x), 1.0 - writes);
    let comet = bell((at.x - head) / 0.34) * writes;
    // Later a gleam runs over it now and then, aslant.
    let runs = params.look.z;
    let slant = at.x + (at.y - size.y * 0.5) * 0.45;
    let gleam = bell((slant - mix(-0.5, size.x + 0.5, runs)) / 0.32) * step(0.0, runs);

    let letters = here.r;
    var colour = gold * letters * there;
    colour = colour + SHINE * letters * (gleam * 0.55 + comet * 0.9);
    colour = colour + LINE * line * (1.0 - letters) * there;
    let glows = here.b * here.b * (1.0 - letters * 0.6);
    colour = colour + GLOW * glows * (0.42 * there + 0.35 * gleam);
    colour = colour + SHINE * here.b * comet * 0.75;
    // Behind it the room is a little darker, so that it is read before a
    // burst.
    let veil = smoothstep(0.0, 0.5, here.b) * 0.34;
    let shade = max(letters, max(line, veil)) * there;
    return vec4<f32>(colour, shade) * params.look.x;
}
