import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import bevy_render::globals::Globals;
import baylee_client_table::rank_art::finish::{Finish, finished_linear, srgb};
import baylee_client_table::rank_art::portrait::unranked;

struct Params {
    kind: vec4<u32>,
    timing: vec4<f32>,
    metal: vec4<f32>,
    gem: vec4<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> motion: vec4<f32>;
@group(1) @binding(1) var<uniform> previous: Params;
@group(1) @binding(2) var old_art: texture_2d<f32>;
@group(1) @binding(3) var old_sampler: sampler;
@group(1) @binding(4) var<uniform> current: Params;
@group(1) @binding(5) var new_art: texture_2d<f32>;
@group(1) @binding(6) var new_sampler: sampler;

fn badge(params: Params, src: vec4<f32>, uv: vec2<f32>) -> vec4<f32> {
    let kind = params.kind;
    if kind.x == 11u {
        return unranked(uv, kind.w == 1u, params.metal.rgb);
    }
    let cycles = round(3600.0 / max(params.timing.x, 1.0));
    let moving = params.timing.x > 0.0 && motion.y > 0.0;
    let phase = select(0.34, fract(globals.time * (cycles / 3600.0)), moving);
    let finish = Finish(phase, kind.x, kind.w, kind.y, kind.z, 1u, 0u, 0u);
    return finished_linear(finish, vec4<f32>(srgb(src.rgb), src.a), src, uv);
}

fn ring(r: f32, radius: f32, width: f32, aa: f32) -> f32 {
    return 1.0 - smoothstep(width, width + aa, abs(r - radius));
}

// Each angular sector emits one streak. Sampling the sector at this pixel
// keeps the cost independent of the number of sparks or the frame rate.
fn sparks(r: f32, angle: f32, t: f32, rising: bool, grade: f32, aa: f32) -> f32 {
    let sectors = 28.0 + 8.0 * grade;
    let at = (angle / 6.2831853 + 0.5) * sectors;
    let seed = fract(sin(19.31 * floor(at) + 1.23) * 723.91);
    let age = clamp((t - seed * 0.18) * (1.1 + 0.65 * seed), 0.0, 1.0);
    let distance = 1.0 - (1.0 - age) * (1.0 - age);
    let radius = select(0.94 - distance * 0.48, 0.42 + distance * (0.40 + seed * 0.14), rising);
    let x = abs(fract(at) - 0.35 - seed * 0.30) * 6.2831853 * r / sectors;
    let y = (r - radius) * (0.23 + 0.77 * age);
    let fade = smoothstep(0.0, 0.10, age) * (1.0 - smoothstep(0.36, 1.0, age));
    return (1.0 - smoothstep(0.004, 0.012 + aa, length(vec2<f32>(x, y)))) * fade;
}

fn aura(p: vec2<f32>, tint: vec3<f32>, t: f32, rising: bool) -> vec4<f32> {
    let r = length(p);
    let aa = max(fwidth(r), 0.002);
    if r >= 1.0 || r < 0.01 { return vec4<f32>(0.0); }
    let angle = atan2(p.y, p.x);
    let grade = motion.x;
    let turn = sign(motion.w) * t;
    let accent = select(vec3<f32>(0.89, 0.27, 0.20), vec3<f32>(1.0, 0.78, 0.39), rising);
    let enamel = mix(tint, accent, select(0.68, 0.28, rising));
    let pulse = 1.0 - smoothstep(0.0, 0.56, abs(t - 0.10));
    let nimbus = ring(r, 0.66, 0.0, 0.34);
    let gleam = pow(max(0.0, cos(2.0 * angle - turn * 2.8)), 9.0);
    let filigree = 0.53 + 0.32 * cos(8.0 * angle + 1.2 * turn);
    let facets = pow(max(0.0, cos(8.0 * angle)), 20.0);
    let rim = ring(r, 0.75, 0.004, aa) * (0.39 + 0.50 * gleam)
        + ring(r, 0.82, 0.003, aa) * filigree
        + ring(r, 0.82, 0.042, aa) * facets * 0.68;
    let rays = pow(max(cos((24.0 + 8.0 * grade) * angle - turn), 0.0), 5.0);
    var light = nimbus * (0.10 + 0.28 * pulse + 0.18 * gleam)
        + rays * ring(r, 0.74, 0.0, 0.25) * (0.10 * grade + select(0.08, 0.70, rising) * pulse);
    var flecks = 0.0;
    if t >= 0.0 && t < 1.1 {
        let wave = 1.0 - pow(max(1.0 - 1.4 * t, 0.0), 2.0);
        let radius = select(0.98 - 0.58 * wave, 0.36 + 0.62 * wave, rising);
        light += ring(r, radius, 0.008, aa + 0.04) * pulse * 0.66;
        flecks = sparks(r, angle, t, rising, grade, aa) * select(0.34, 1.0, rising);
    }
    let shine = clamp(0.8 * rim + 0.7 * flecks + 0.20 * pulse, 0.0, 1.0);
    let alpha = min(light + rim + flecks, 0.94) * (1.0 - smoothstep(0.96, 1.0, r));
    return vec4<f32>(mix(enamel, vec3<f32>(1.0, 0.91, 0.77), shine), alpha);
}

@fragment fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    // Both paintings move together, so even identical helmet silhouettes
    // stay solid while their division clasps are being replaced.
    let elapsed = globals.time - motion.z;
    let t = select(1.6, select(elapsed, elapsed + 3600.0, elapsed < -10.0), motion.y > 0.5);
    let rising = motion.w > 0.0;
    let progress = clamp(0.5 + t / abs(motion.w), 0.0, 1.0);
    let crest = sin(3.14159265 * progress);
    let rise = -0.085 * crest;
    // A short lift, then a drop which accelerates into a restrained rebound.
    let drop = -0.030 * sin(6.2831853 * progress) +
        0.085 * smoothstep(0.34, 0.70, progress) * (1.0 - smoothstep(0.70, 1.0, progress));
    let lift = select(drop, rise, rising);
    let scale = 0.80 + select(-0.08, 0.095, rising) * crest;
    let uv = (in.uv - vec2<f32>(0.50, 0.50 + lift)) / scale + 0.50;
    let old = badge(previous, textureSample(old_art, old_sampler, uv), uv);
    let next = badge(current, textureSample(new_art, new_sampler, uv), uv);

    // A shallow chevron of light sweeps the artwork from the foot up on a
    // promotion. On a drop the cooler edge descends from the crown instead.
    let height = select(uv.y, 1.0 - uv.y, rising);
    let edge = height + 0.22 * abs(uv.x - 0.5) - mix(-0.10, 1.20, progress);
    let blend = 1.0 - smoothstep(-0.065, 0.065, edge);
    let power = 1.0 - smoothstep(0.0, 0.14, abs(edge));
    let beam = 1.0 - smoothstep(0.0, 0.022, abs(edge));
    let flash = select(vec3<f32>(0.44, 0.09, 0.06), vec3<f32>(1.0, 0.70, 0.24), rising);
    let glow = aura(2.0 * in.uv - 1.0, mix(previous.gem.rgb, current.gem.rgb, progress), t, rising);
    // Premultiplied mixing retains transparent edges and holes in the art.
    let weight = vec2<f32>(old.a * (1.0 - blend), next.a * blend);
    let coverage = weight.x + weight.y;
    let light = flash * (0.42 * power + 0.78 * beam);
    let art_rgb = old.rgb * weight.x + next.rgb * weight.y + light * coverage;
    let behind = glow.a * (1.0 - coverage);
    let alpha = coverage + behind;
    return vec4<f32>((art_rgb + glow.rgb * behind) / max(alpha, 0.00001), alpha);
}
