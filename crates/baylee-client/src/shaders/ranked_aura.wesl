// Animated shader surface for Ranked matchmaking search, queue CTA and
// leaderboard podium highlights:
//   mode 0 = Matchmaking (firelight, rising embers and two diffuse ribbons)
//   mode 1 = Match found flare (converging radiant halo + edge shimmer)
//   mode 2 = Leaderboard podium / crest metallic shimmer
//   mode 3 = Ornate Queue CTA ("Gegner suchen") ember/gold shimmer & filigree glow
//
// Uniforms only; respects `motion == 0.0` (reduce_motion) by holding a clean
// static glow with zero time animation.

import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct RankedAuraParams {
    /// Primary glow colour (linear RGB; alpha unused).
    accent: vec4<f32>,
    /// Secondary rim/flare colour (linear RGB; alpha unused).
    secondary: vec4<f32>,
    /// 0.0 = matchmaking firelight, 1.0 = match found, 2.0 = podium, 3.0 = queue CTA.
    mode: f32,
    /// Overall intensity multiplier (0.0..1.5).
    intensity: f32,
    /// 1.0 = animated, 0.0 = static (reduce_motion).
    motion: f32,
    /// Extra phase/hover boost (0.0..1.0).
    boost: f32,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: RankedAuraParams;

const PI: f32 = 3.14159265;

// Each column has a single ember with its own height, speed and life.
// The two layers use offset columns so their points do not rise in rows.
fn embers(uv: vec2<f32>, size: vec2<f32>, t: f32, layer: f32) -> f32 {
    let columns = 7.0 + layer * 3.0;
    let drift = sin(uv.y * 8.0 + layer * 3.1 + t * 0.3) * 0.035;
    let across = (uv.x + drift) * columns + layer * 0.5;
    let seed = fract((floor(across) + layer * 17.0 + 1.0) * 0.618034);
    let age = fract(seed * 1.71 + t * (0.075 + seed * 0.04));
    let y = 0.91 - age * (0.68 + seed * 0.13);
    let side = across - floor(across) - 0.25 - seed * 0.5;
    let pixel = vec2<f32>(side * size.x / columns, (uv.y - y) * size.y);
    let radius = length(pixel);
    let life = smoothstep(0.0, 0.2, age) * (1.0 - smoothstep(0.53, 1.0, age));
    let core = 1.0 - smoothstep(0.65, 1.65, radius);
    let glow = 1.0 - smoothstep(1.0, 5.2, radius);
    return (core * 0.38 + glow * 0.12) * life;
}

fn firelight(uv: vec2<f32>, size: vec2<f32>, t: f32, edge: f32) -> vec2<f32> {
    let breath = 0.5 + 0.5 * sin(t * 0.8);
    let focus = vec2<f32>(0.50 + 0.07 * sin(t * 0.47), 1.04);
    let hearth = 1.0 - smoothstep(0.0, 0.96, length((uv - focus) * vec2<f32>(1.16, 1.02)));
    let envelope = sin(PI * uv.x);
    let sweep = sin(uv.x * PI * 1.55 + t * 0.36);
    let ribbon_y = 0.77 - envelope * 0.24 + sweep * 0.09;
    let sash = 1.0 - smoothstep(0.0, 0.12, abs(uv.y - ribbon_y));
    let thread_y = 0.80 - envelope * 0.19 - sweep * 0.10;
    let thread = 1.0 - smoothstep(0.004, 0.046, abs(uv.y - thread_y));
    let vapor = (sash * 0.095 + thread * 0.065) * envelope;
    let sparks = embers(uv, size, t, 0.0) + embers(uv, size, t, 1.0);
    let rim = edge * edge * (0.055 + 0.035 * breath);
    let wash = hearth * hearth * (0.20 + 0.05 * breath);
    return vec2<f32>(wash + vapor + rim + sparks, vapor * 3.0 + sparks * 3.0);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let size = max(in.size, vec2<f32>(1.0, 1.0));
    let p = (in.uv - vec2<f32>(0.5, 0.5)) * size;
    let r = min(in.border_radius_x.x, min(size.x, size.y) * 0.5);
    let q = abs(p) - size * 0.5 + vec2<f32>(r, r);
    let d = length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
    let inside = clamp(0.5 - d, 0.0, 1.0);
    if inside <= 0.001 {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    let t = globals.time * params.motion;
    let aspect = size.x / size.y;
    let edge = clamp(1.0 - abs(d) / 10.0, 0.0, 1.0);

    var rgb = params.accent.rgb;
    var alpha = 0.0;

    if params.mode < 0.5 {
        let light = firelight(in.uv, size, t, edge);
        rgb = mix(params.accent.rgb, params.secondary.rgb, clamp(light.y, 0.0, 1.0));
        alpha = light.x * params.intensity;
    } else if params.mode < 1.5 {
        // Mode 1: Match Found — radiant converging halo & luminous sheen
        let centered = vec2<f32>((in.uv.x - 0.5) * aspect, in.uv.y - 0.5);
        let dist = length(centered);
        let pulse = 0.5 + 0.5 * sin(t * 4.2);
        let halo = exp(-dist * 2.4) * (0.22 + 0.10 * pulse);
        let u = in.uv.x * aspect + (1.0 - in.uv.y) * 0.5;
        let scan = fract(t * 0.55) * (aspect + 1.4) - 0.7;
        let band = exp(-pow((u - scan) / 0.28, 2.0)) * (0.16 + 0.08 * params.motion);
        rgb = mix(params.accent.rgb, params.secondary.rgb, clamp(halo * 2.0 + band, 0.0, 1.0));
        alpha = (halo + band + edge * edge * (0.18 + 0.10 * pulse)) * params.intensity;
    } else if params.mode < 2.5 {
        // Mode 2: Leaderboard podium & crest metallic shimmer
        let u = in.uv.x * aspect + (1.0 - in.uv.y) * 0.35;
        let phase = fract(t * 0.14) * (aspect + 2.2) - 1.1;
        let shimmer = exp(-pow((u - phase) / 0.43, 2.0)) * params.motion;
        let left_glow = exp(-in.uv.x * 5.0) * (0.12 + 0.08 * params.boost);
        let top_glow = (1.0 - in.uv.y) * (1.0 - in.uv.y) * 0.07;
        let rim = edge * edge * (0.08 + 0.12 * params.boost);
        rgb = mix(params.accent.rgb, params.secondary.rgb, clamp(shimmer * 0.8 + params.boost * 0.4, 0.0, 1.0));
        alpha = (left_glow + top_glow + rim + shimmer * (0.09 + 0.07 * params.boost)) * params.intensity;
    } else {
        // Mode 3: Ornate Queue CTA ("Gegner suchen") — ember hearth, gold metallic
        // shimmer band, corner jewel flare, and subtle flanking sparks.
        let breath = 0.5 + 0.5 * sin(t * 1.15);
        let hearth = exp(-length((in.uv - vec2<f32>(0.50, 0.96)) * vec2<f32>(1.15, 1.35)) * 2.1);
        let hearth_glow = hearth * (0.20 + 0.08 * breath + 0.14 * params.boost);

        let u = in.uv.x * aspect + (1.0 - in.uv.y) * 0.42;
        var shimmer = exp(-pow((in.uv.x - 0.50) * aspect / 0.65, 2.0)) * (0.10 + 0.08 * params.boost);
        if params.motion > 0.5 {
            let phase = fract(t * 0.24) * (aspect + 2.4) - 1.2;
            let band = exp(-pow((u - phase) / 0.34, 2.0));
            shimmer = band * (0.18 + 0.16 * params.boost) + shimmer * 0.45;
        }

        let flank = smoothstep(0.18, 0.52, abs(in.uv.x - 0.5) * 2.0);
        let sparks = (embers(in.uv, size, t * 0.9, 0.0) + embers(in.uv, size, t * 0.85, 1.0) * 0.65)
            * (0.45 + 0.55 * flank);

        let top_crown = (1.0 - smoothstep(0.0, 0.24, in.uv.y)) * (0.13 + 0.12 * params.boost);
        let rim = edge * edge * (0.22 + 0.16 * params.boost + 0.05 * breath);
        let corner_uv = abs(in.uv - vec2<f32>(0.5, 0.5)) * 2.0;
        let corner_flare = pow(clamp(corner_uv.x * corner_uv.y, 0.0, 1.0), 4.0)
            * (0.24 + 0.20 * params.boost);

        let gold_mix = clamp(shimmer * 2.4 + rim * 1.3 + corner_flare * 1.4 + sparks * 2.2, 0.0, 1.0);
        rgb = mix(params.accent.rgb, params.secondary.rgb, gold_mix);
        alpha = (hearth_glow + shimmer + sparks + top_crown + rim + corner_flare) * params.intensity;
    }

    let max_alpha = select(0.65, 0.86, params.mode >= 2.5);
    return vec4<f32>(rgb, clamp(alpha * inside, 0.0, max_alpha));
}
