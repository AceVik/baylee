// Animated shader surface for Ranked matchmaking search, league-adaptive queue
// CTA, match-found celebration, disabled/recover calm frame, and leaderboard
// podium highlights:
//   mode 0 = Searching / In Queue (rising arcane/ember sparks + scanning light ribbon)
//   mode 1 = Match Found (converging golden/league halo burst + radiant sweep)
//   mode 2 = Leaderboard podium / self-row metallic shimmer
//   mode 3 = Queue CTA ("Gegner suchen") — Ready/Idle breathing sheen & subtle rim,
//            Hover bright surge + orbiting specular edge glint (`boost` 0..1)
//   mode 4 = Disabled / Recover — subdued calm satin frame with zero hectic motion
//
// Uniforms only; respects `motion == 0.0` (reduce_motion) by holding a clean
// static composition with zero time animation.

import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct RankedAuraParams {
    /// Primary glow colour (linear RGB; alpha unused).
    accent: vec4<f32>,
    /// Secondary rim/flare/gem colour (linear RGB; alpha unused).
    secondary: vec4<f32>,
    /// 0 = search, 1 = found, 2 = podium, 3 = queue CTA, 4 = disabled/recover.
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

// Each column has a single spark/ember with its own height, speed and life.
// The two layers use offset columns so their points do not rise in rows.
fn embers(uv: vec2<f32>, size: vec2<f32>, t: f32, layer: f32) -> f32 {
    let columns = 7.0 + layer * 3.0;
    let drift = sin(uv.y * 8.0 + layer * 3.1 + t * 0.32) * 0.035;
    let across = (uv.x + drift) * columns + layer * 0.5;
    let seed = fract((floor(across) + layer * 17.0 + 1.0) * 0.618034);
    let age = fract(seed * 1.71 + t * (0.08 + seed * 0.045));
    let y = 0.92 - age * (0.70 + seed * 0.14);
    let side = across - floor(across) - 0.25 - seed * 0.5;
    let pixel = vec2<f32>(side * size.x / columns, (uv.y - y) * size.y);
    let radius = length(pixel);
    let life = smoothstep(0.0, 0.20, age) * (1.0 - smoothstep(0.55, 1.0, age));
    let core = 1.0 - smoothstep(0.65, 1.65, radius);
    let glow = 1.0 - smoothstep(1.0, 5.2, radius);
    return (core * 0.40 + glow * 0.13) * life;
}

// Mode 0: Searching / In Queue — arcane/ember firelight, rising sparks, weaving
// ribbons, and a smooth horizontal scanning light ribbon.
fn search_aura(uv: vec2<f32>, size: vec2<f32>, t: f32, edge: f32, motion: f32) -> vec2<f32> {
    let breath = 0.5 + 0.5 * sin(t * 0.95);
    let focus = vec2<f32>(0.50 + 0.08 * sin(t * 0.52), 1.03);
    let hearth = 1.0 - smoothstep(0.0, 0.96, length((uv - focus) * vec2<f32>(1.14, 1.02)));
    let envelope = sin(PI * uv.x);
    let sweep = sin(uv.x * PI * 1.55 + t * 0.40);
    let ribbon_y = 0.76 - envelope * 0.24 + sweep * 0.09;
    let sash = 1.0 - smoothstep(0.0, 0.12, abs(uv.y - ribbon_y));
    let thread_y = 0.80 - envelope * 0.18 - sweep * 0.10;
    let thread = 1.0 - smoothstep(0.004, 0.044, abs(uv.y - thread_y));
    let vapor = (sash * 0.10 + thread * 0.07) * envelope;

    // Smooth scanning light ribbon sweeping back and forth across the search frame.
    let scan_x = 0.50 + 0.44 * sin(t * 1.12);
    let scan_band = exp(-pow((uv.x - scan_x) / 0.13, 2.0))
        * (0.13 + 0.06 * breath)
        * (0.35 + 0.65 * motion);
    let scan_core = exp(-pow((uv.x - scan_x) / 0.032, 2.0)) * 0.12 * motion;

    let sparks = embers(uv, size, t * 1.05, 0.0) + embers(uv, size, t * 0.92, 1.0);
    let rim = edge * edge * (0.095 + 0.055 * breath);
    let wash = hearth * hearth * (0.21 + 0.06 * breath);
    let total = wash + vapor + scan_band + scan_core + rim + sparks;
    let mix_t = vapor * 2.8 + sparks * 3.0 + scan_core * 4.0 + scan_band * 1.6;
    return vec2<f32>(total, mix_t);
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
    let corner_uv = abs(in.uv - vec2<f32>(0.5, 0.5)) * 2.0;
    let corner_flare = pow(clamp(corner_uv.x * corner_uv.y, 0.0, 1.0), 4.0);

    var rgb = params.accent.rgb;
    var alpha = 0.0;

    if params.mode < 0.5 {
        // Mode 0: Searching / In Queue — rising arcane/ember sparks + scanning light ribbon.
        let light = search_aura(in.uv, size, t, edge, params.motion);
        rgb = mix(params.accent.rgb, params.secondary.rgb, clamp(light.y, 0.0, 1.0));
        alpha = light.x * params.intensity;
    } else if params.mode < 1.5 {
        // Mode 1: Match Found — converging golden/league halo burst & luminous sheen.
        let centered = vec2<f32>((in.uv.x - 0.5) * aspect, in.uv.y - 0.5);
        let dist = length(centered);
        let pulse = 0.5 + 0.5 * sin(t * 4.2);
        let halo = exp(-dist * 2.15) * (0.24 + 0.11 * pulse);

        let ring_a = fract(-t * 0.68);
        let ring_b = fract(-t * 0.68 + 0.5);
        let wave_a = exp(-pow((dist - ring_a * 0.92) / 0.075, 2.0))
            * (1.0 - ring_a)
            * smoothstep(0.0, 0.14, ring_a);
        let wave_b = exp(-pow((dist - ring_b * 0.92) / 0.085, 2.0))
            * (1.0 - ring_b)
            * smoothstep(0.0, 0.14, ring_b);
        let converge = (wave_a + wave_b * 0.70) * 0.26 * params.motion;

        let u = in.uv.x * aspect + (1.0 - in.uv.y) * 0.5;
        let scan = fract(t * 0.58) * (aspect + 1.4) - 0.7;
        let band = exp(-pow((u - scan) / 0.26, 2.0)) * (0.16 + 0.09 * params.motion);
        let rim = edge * edge * (0.22 + 0.12 * pulse);

        rgb = mix(
            params.accent.rgb,
            params.secondary.rgb,
            clamp(halo * 1.8 + converge * 2.5 + band * 1.4, 0.0, 1.0),
        );
        alpha = (halo + converge + band + rim + corner_flare * 0.16) * params.intensity;
    } else if params.mode < 2.5 {
        // Mode 2: Leaderboard podium & self-row metallic shimmer.
        let u = in.uv.x * aspect + (1.0 - in.uv.y) * 0.35;
        let phase = fract(t * 0.14) * (aspect + 2.2) - 1.1;
        let shimmer = exp(-pow((u - phase) / 0.43, 2.0)) * params.motion;
        let left_glow = exp(-in.uv.x * 5.0) * (0.12 + 0.08 * params.boost);
        let top_glow = (1.0 - in.uv.y) * (1.0 - in.uv.y) * 0.07;
        let rim = edge * edge * (0.08 + 0.12 * params.boost);
        rgb = mix(
            params.accent.rgb,
            params.secondary.rgb,
            clamp(shimmer * 0.8 + params.boost * 0.4, 0.0, 1.0),
        );
        alpha = (left_glow + top_glow + rim + shimmer * (0.09 + 0.07 * params.boost))
            * params.intensity;
    } else if params.mode < 3.5 {
        // Mode 3: League-Adaptive Queue CTA ("Gegner suchen") —
        //   Ready/Idle (`boost == 0`): calm league-tinted breathing sheen & subtle rim.
        //   Hover (`boost -> 1`): bright central surge + orbiting specular edge glint + sparks.
        let breath = 0.5 + 0.5 * sin(t * 1.15);
        let hearth = exp(-length((in.uv - vec2<f32>(0.50, 0.96)) * vec2<f32>(1.12, 1.32)) * 2.15);
        let hearth_glow = hearth * (0.18 + 0.07 * breath + 0.16 * params.boost);

        // Bright radial hover surge across the CTA body.
        let surge_dist = length((in.uv - vec2<f32>(0.50, 0.48)) * vec2<f32>(1.05, 1.48));
        let hover_surge = exp(-surge_dist * 1.85) * 0.24 * params.boost;

        // Diagonal league-tinted metallic sheen band.
        let u = in.uv.x * aspect + (1.0 - in.uv.y) * 0.42;
        var shimmer = exp(-pow((in.uv.x - 0.50) * aspect / 0.68, 2.0)) * (0.09 + 0.08 * params.boost);
        if params.motion > 0.5 {
            let phase = fract(t * (0.20 + 0.12 * params.boost)) * (aspect + 2.4) - 1.2;
            let width = 0.36 - 0.08 * params.boost;
            let band = exp(-pow((u - phase) / width, 2.0));
            shimmer = band * (0.16 + 0.22 * params.boost) + shimmer * 0.42;
        }

        // Dual orbiting specular edge glints around the rounded perimeter on Hover.
        let perim = atan2(p.y * aspect, p.x) / (2.0 * PI) + 0.5;
        let glint_a = exp(-pow(abs(fract(perim - t * 0.34) - 0.5) * 6.5, 2.0));
        let glint_b = exp(-pow(abs(fract(perim - t * 0.34 + 0.5) - 0.5) * 6.5, 2.0));
        let edge_glint = edge * edge * (glint_a + glint_b * 0.65)
            * params.boost
            * (0.25 + 0.50 * params.motion);

        // Flanking league-tinted sparks that awaken subtly on hover.
        let flank = smoothstep(0.18, 0.52, abs(in.uv.x - 0.5) * 2.0);
        let sparks = (embers(in.uv, size, t * 0.90, 0.0) + embers(in.uv, size, t * 0.84, 1.0) * 0.65)
            * (0.35 + 0.65 * flank)
            * (0.38 + 0.62 * params.boost);

        let top_crown = (1.0 - smoothstep(0.0, 0.24, in.uv.y)) * (0.11 + 0.14 * params.boost);
        let rim = edge * edge * (0.18 + 0.18 * params.boost + 0.05 * breath);
        let corners = corner_flare * (0.18 + 0.28 * params.boost);

        let gem_mix = clamp(
            shimmer * 2.2 + edge_glint * 2.6 + rim * 1.15 + corners * 1.45 + sparks * 2.2,
            0.0,
            1.0,
        );
        rgb = mix(params.accent.rgb, params.secondary.rgb, gem_mix);
        alpha = (hearth_glow + hover_surge + shimmer + edge_glint + sparks + top_crown + rim + corners)
            * params.intensity;
    } else {
        // Mode 4: Disabled / Recover — subdued calm satin frame, zero frantic motion.
        let satin_top = (1.0 - smoothstep(0.0, 0.30, in.uv.y)) * 0.10;
        let calm_rim = edge * edge * (0.15 + 0.06 * params.boost);
        let calm_corner = corner_flare * 0.09;
        let soft_wash = exp(-length((in.uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(1.1, 1.4)) * 1.7) * 0.07;
        rgb = mix(params.accent.rgb, params.secondary.rgb, clamp(calm_rim * 1.5 + satin_top * 2.0, 0.0, 1.0));
        alpha = (satin_top + calm_rim + calm_corner + soft_wash) * params.intensity;
    }

    let max_alpha = select(0.68, 0.88, params.mode >= 2.5 && params.mode < 3.5);
    return vec4<f32>(rgb, clamp(alpha * inside, 0.0, max_alpha));
}
