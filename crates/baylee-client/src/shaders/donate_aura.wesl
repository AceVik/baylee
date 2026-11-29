// Luminous rose-gold shimmer & liquid-light progress shader for the unified
// front-door Support/Funding card and sheet (`lobby/front/donate.rs`).
//
// Uniforms only (one small block per dressed surface). Under `reduce_motion`
// (`motion` == 0.0) nothing reads `globals.time`, so an idle screen stays still
// and asks for no extra frames.
//
// Modes encoded by `params.mode`:
// - `mode < 0.0`: card aura (rose-gold top glow, breathing rim, diagonal shimmer
//   ribbon every 3.8 s, hover bloom and click-pulse surge).
// - `0.0 <= mode <= 1.2`: liquid-light progress bar fill from rose through coral
//   to warm gold up to `fill = clamp(mode, 0.0, 1.0)` with a travelling specular
//   pulse and glowing leading ember (or dormant scan shimmer when empty).
// - `mode > 1.5`: translucent glossy highlight + sweeping specular glint layered
//   over the multi-platform split bar up to `fill = clamp(mode - 2.0, 0.0, 1.0)`.

import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct DonateAuraParams {
    /// Primary rose glow colour (linear); alpha unused.
    rose: vec4<f32>,
    /// Warm gold accent colour (linear); alpha unused.
    gold: vec4<f32>,
    /// Render mode & fill fraction (see header comment).
    mode: f32,
    /// Pointer hover warmth in `0.0..=1.0`, eased.
    hover: f32,
    /// Click pulse intensity in `0.0..=1.0`.
    pulse: f32,
    /// `1.0` animates on `globals.time`, `0.0` holds still (`reduce_motion`).
    motion: f32,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: DonateAuraParams;

const CARD_SWEEP_PERIOD: f32 = 3.8;
const BAR_WAVE_PERIOD: f32 = 2.6;
const BREATH_PERIOD: f32 = 3.2;
const TAU: f32 = 6.28318530718;

fn rounded_mask(uv: vec2<f32>, size: vec2<f32>, radius_in: f32) -> f32 {
    let p = (uv - vec2<f32>(0.5, 0.5)) * size;
    let r = min(radius_in, min(size.x, size.y) * 0.5);
    let q = abs(p) - size * 0.5 + vec2<f32>(r, r);
    let d = length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
    return clamp(0.5 - d, 0.0, 1.0);
}

fn gaussian(dist: f32, width: f32) -> f32 {
    let n = dist / max(width, 0.001);
    return exp(-(n * n));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let size = max(in.size, vec2<f32>(1.0, 1.0));
    let inside = rounded_mask(in.uv, size, in.border_radius_x.x);
    if inside <= 0.001 {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    let animated = params.motion > 0.5;
    let t = select(0.0, globals.time, animated);
    let warm_tint = mix(params.rose.rgb, params.gold.rgb, clamp(in.uv.x * 0.85 + 0.15 * (1.0 - in.uv.y), 0.0, 1.0));

    // Mode 1: Card aura & periodic diagonal shimmer ribbon.
    if params.mode < 0.0 {
        let breath = select(0.45, 0.5 + 0.5 * sin(t * TAU / BREATH_PERIOD), animated);
        let top_fall = 1.0 - in.uv.y;
        let top_glow = top_fall * top_fall * (0.09 + 0.05 * breath + 0.11 * params.hover + 0.24 * params.pulse);

        // Subtle warm corner bloom near the heart badge on the upper-left.
        let badge_dx = (in.uv.x - 0.14) * (size.x / max(size.y, 1.0));
        let badge_dy = in.uv.y - 0.30;
        let badge_bloom = exp(-((badge_dx * badge_dx + badge_dy * badge_dy) * 2.2))
            * (0.07 + 0.06 * breath + 0.10 * params.hover);

        // Periodic diagonal shimmer ribbon: sweeps smoothly across, then rests.
        var sweep = 0.0;
        if animated {
            let aspect = size.x / size.y;
            let u = in.uv.x * aspect + (1.0 - in.uv.y) * 0.55;
            let cycle = fract(t / CARD_SWEEP_PERIOD);
            // Active during the first 38% of each cycle (or faster on hover).
            let window = clamp(cycle / 0.38, 0.0, 1.0);
            let in_window = step(cycle, 0.38);
            let travel = aspect + 1.8;
            let at = window * travel - 0.9;
            let ribbon = gaussian(u - at, 0.28) * in_window;
            let hover_cycle = fract(t / 1.9);
            let hover_at = hover_cycle * travel - 0.9;
            let hover_ribbon = gaussian(u - hover_at, 0.32) * params.hover;
            sweep = ribbon * (0.14 + 0.10 * params.hover) + hover_ribbon * 0.14;
        } else if params.hover > 0.001 {
            // Static centred sheen under reduced motion.
            let center_band = gaussian(in.uv.x - 0.5, 0.24);
            sweep = params.hover * 0.11 * center_band;
        }

        // Crisp 1.5 px top rim gleam.
        let top_rim = smoothstep(2.5 / size.y, 0.0, in.uv.y) * (0.16 + 0.18 * params.hover + 0.28 * params.pulse);
        let intensity = top_glow + badge_bloom + sweep + top_rim + 0.16 * params.pulse;
        let col = mix(warm_tint, vec3<f32>(1.0, 0.94, 0.88), clamp(sweep * 2.2 + top_rim + 0.35 * params.pulse, 0.0, 0.72));
        return vec4<f32>(col, clamp(intensity * inside, 0.0, 0.92));
    }

    // Mode 3: Glossy liquid-light shimmer overlay over the sheet's multi-platform split bar.
    if params.mode > 1.5 {
        let fill = clamp(params.mode - 2.0, 0.0, 1.0);
        if fill <= 0.002 {
            return vec4<f32>(0.0, 0.0, 0.0, 0.0);
        }
        let edge_soft = 1.5 / size.x;
        let fill_mask = 1.0 - smoothstep(fill - edge_soft, fill + edge_soft, in.uv.x);
        // Subtle glossy upper ridge along filled bar.
        let top_spec = (1.0 - in.uv.y) * (1.0 - in.uv.y) * 0.24 * fill_mask;
        var glint = 0.0;
        if animated {
            let phase = fract(t / BAR_WAVE_PERIOD);
            let at = phase * (fill + 0.34) - 0.17;
            glint = gaussian(in.uv.x - at, 0.09) * 0.42 * fill_mask;
        }
        let tip = gaussian(in.uv.x - fill, 0.025) * step(0.02, fill) * step(fill, 0.995) * 0.48;
        let col = mix(vec3<f32>(1.0, 0.95, 0.88), params.gold.rgb, 0.25);
        return vec4<f32>(col, clamp((top_spec + glint + tip) * inside, 0.0, 0.85));
    }

    // Mode 2: Integrated corner progress bar liquid-light fill.
    let raw_fill = clamp(params.mode, 0.0, 1.0);
    if raw_fill <= 0.001 {
        // Dormant inviting rose-gold shimmer scan across an unpopulated/0% bar.
        var scan = 0.0;
        if animated {
            let phase = fract(t / CARD_SWEEP_PERIOD);
            let at = phase * 1.5 - 0.25;
            scan = gaussian(in.uv.x - at, 0.14) * (0.20 + 0.18 * params.hover);
        } else {
            scan = 0.10 + 0.10 * params.hover;
        }
        let col = mix(params.rose.rgb, params.gold.rgb, in.uv.x);
        return vec4<f32>(col, clamp(scan * inside, 0.0, 0.65));
    }

    let fill = max(raw_fill, 0.028);
    let edge_soft = 1.5 / size.x;
    let fill_mask = 1.0 - smoothstep(fill - edge_soft, fill + edge_soft, in.uv.x);

    // Rich rose -> coral -> warm gold gradient across the bar.
    let t_x = clamp(in.uv.x / max(fill, 0.05), 0.0, 1.0);
    let coral = mix(params.rose.rgb, params.gold.rgb, 0.45);
    let base_col = mix(
        mix(params.rose.rgb, coral, clamp(t_x * 1.6, 0.0, 1.0)),
        params.gold.rgb,
        smoothstep(0.45, 1.0, t_x),
    );
    // Upper glossy liquid highlight.
    let top_ridge = (1.0 - in.uv.y) * (1.0 - in.uv.y) * 0.34;
    var wave = 0.0;
    if animated {
        let phase = fract(t / BAR_WAVE_PERIOD);
        let at = phase * (fill + 0.36) - 0.18;
        wave = gaussian(in.uv.x - at, 0.11) * (0.42 + 0.22 * params.hover);
    }
    let pulse_lift = 0.22 * params.pulse + 0.12 * params.hover;
    let lit_col = mix(base_col, vec3<f32>(1.0, 0.96, 0.90), clamp(top_ridge + wave + pulse_lift, 0.0, 0.78));

    // Leading glowing ember at the progress front (when not yet at 100%).
    let show_tip = step(0.025, fill) * step(fill, 0.995);
    let tip_glow = gaussian(in.uv.x - fill, 0.045) * show_tip * (0.58 + 0.22 * params.hover);
    let out_col = mix(lit_col, vec3<f32>(1.0, 0.92, 0.78), clamp(tip_glow * 0.85, 0.0, 1.0));
    let out_alpha = max(fill_mask * 0.96, tip_glow * 0.72);
    return vec4<f32>(out_col, clamp(out_alpha * inside, 0.0, 1.0));
}
