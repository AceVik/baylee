// Animated shader surface for Ranked matchmaking search and leaderboard podium
// highlights:
//   mode 0 = Matchmaking radar (expanding sonar pulses + sweeping search arc)
//   mode 1 = Match found flare (converging radiant halo + edge shimmer)
//   mode 2 = Leaderboard podium / crest metallic shimmer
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
    /// 0.0 = radar search, 1.0 = match found, 2.0 = podium shimmer.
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
const TAU: f32 = 6.28318530;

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
        // Mode 0: Matchmaking radar — concentric sonar rings + rotating scan arc
        let centered = vec2<f32>((in.uv.x - 0.5) * aspect, in.uv.y - 0.5);
        let dist = length(centered);
        let max_r = max(0.55, aspect * 0.45);
        let norm_r = dist / max_r;

        // Two staggered expanding sonar rings
        let r1 = fract(t * 0.42);
        let r2 = fract(t * 0.42 + 0.5);
        let ring1 = exp(-pow((norm_r - r1) / 0.055, 2.0)) * (1.0 - r1);
        let ring2 = exp(-pow((norm_r - r2) / 0.055, 2.0)) * (1.0 - r2);

        // Rotating radar sweep beam
        let angle = atan2(centered.y, centered.x);
        let beam = fract((angle - t * 1.35) / TAU);
        let sweep = pow(1.0 - beam, 6.0) * smoothstep(1.05, 0.12, norm_r) * params.motion;

        // Soft top-to-bottom atmospheric wash + subtle animated border pulse
        let breath = 0.5 + 0.5 * sin(t * 2.4);
        let wash = (1.0 - in.uv.y) * 0.08 + edge * edge * (0.10 + 0.08 * breath);
        let energy = (ring1 + ring2) * 0.24 + sweep * 0.16;

        rgb = mix(params.accent.rgb, params.secondary.rgb, clamp(sweep + ring1 * 0.6, 0.0, 1.0));
        alpha = (wash + energy) * params.intensity;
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
    } else {
        // Mode 2: Leaderboard podium & crest metallic shimmer
        let u = in.uv.x * aspect + (1.0 - in.uv.y) * 0.35;
        let phase = fract(t * 0.26) * (aspect + 2.2) - 1.1;
        let shimmer = exp(-pow((u - phase) / 0.36, 2.0)) * params.motion;
        let left_glow = exp(-in.uv.x * 5.0) * (0.12 + 0.08 * params.boost);
        let top_glow = (1.0 - in.uv.y) * (1.0 - in.uv.y) * 0.07;
        let rim = edge * edge * (0.08 + 0.12 * params.boost);
        rgb = mix(params.accent.rgb, params.secondary.rgb, clamp(shimmer * 0.8 + params.boost * 0.4, 0.0, 1.0));
        alpha = (left_glow + top_glow + rim + shimmer * (0.09 + 0.07 * params.boost)) * params.intensity;
    }

    return vec4<f32>(rgb, clamp(alpha * inside, 0.0, 0.65));
}
