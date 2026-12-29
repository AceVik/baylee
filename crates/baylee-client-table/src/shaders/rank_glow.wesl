// Animated silhouette-aware shadow-glow for borderless seasonal rank emblems
// (both player and deck rank badges on the pre-table loading screen).
//
// Samples the rank badge alpha across concentric rings to cast a sculpted
// downward contact shadow and a breathing, tier-tinted luminous aura that
// follows the emblem contour cleanly with zero box or circular backdrop.
// Honors `params.timing.y == 0.0` (`reduce_motion`) by freezing to a calm,
// static glow with zero time animation.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import bevy_render::globals::Globals;

struct GlowParams {
    // Linear RGB tier metal colour; alpha carries glow intensity (0.45..1.15).
    metal: vec4<f32>,
    // Linear RGB tier gem colour; alpha > 0.5 when a rank painting texture is bound.
    gem: vec4<f32>,
    // x: loop period (seconds), y: motion (1.0 animated, 0.0 reduced),
    // z: UV scale factor (1.0 + 2.0 * pad_ratio), w: normalized tier prestige (0.0..1.0).
    timing: vec4<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: GlowParams;
@group(1) @binding(1) var painting: texture_2d<f32>;
@group(1) @binding(2) var paint_sampler: sampler;

const TAU: f32 = 6.28318530718;

fn sample_alpha(uv: vec2<f32>) -> f32 {
    let in_x = step(0.0, uv.x) * step(uv.x, 1.0);
    let in_y = step(0.0, uv.y) * step(uv.y, 1.0);
    let clamped = clamp(uv, vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0));
    return textureSampleLevel(painting, paint_sampler, clamped, 0.0).a * in_x * in_y;
}

// The mean of eight points on a ring. `ways` are two directions an eighth of
// a turn apart, and the other six are these two in quarter turns.
fn ring_blur(center: vec2<f32>, radius: f32, ways: vec4<f32>) -> f32 {
    let a = ways.xy * radius;
    let b = ways.zw * radius;
    let a_turned = vec2<f32>(-a.y, a.x);
    let b_turned = vec2<f32>(-b.y, b.x);
    return (sample_alpha(center + a) + sample_alpha(center + b)
        + sample_alpha(center + a_turned) + sample_alpha(center + b_turned)
        + sample_alpha(center - a) + sample_alpha(center - b)
        + sample_alpha(center - a_turned) + sample_alpha(center - b_turned)) * 0.125;
}

// Each ring stands a little turned against the others, so that no contour
// repeats: by nothing, a sixteenth, a thirty-second and a 25th of a turn.
const NEAR_WAYS: vec4<f32> = vec4<f32>(1.0, 0.0, 0.707107, 0.707107);
const MID_WAYS: vec4<f32> = vec4<f32>(0.923879, 0.382684, 0.382682, 0.92388);
const FAR_WAYS: vec4<f32> = vec4<f32>(0.980795, 0.195042, 0.555612, 0.831442);
const SHADOW_WAYS: vec4<f32> = vec4<f32>(0.968912, 0.247404, 0.510184, 0.860065);

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv - vec2<f32>(0.5, 0.5);
    let edge_d = max(abs(p.x), abs(p.y)) * 2.0;
    let quad_fade = 1.0 - smoothstep(0.72, 0.99, edge_d);
    if quad_fade <= 0.001 {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    let inv_scale = max(params.timing.z, 1.0);
    let euv = p * inv_scale + vec2<f32>(0.5, 0.5);
    let has_tex = params.gem.w > 0.5;
    let tier_norm = clamp(params.timing.w, 0.0, 1.0);

    let moving = params.timing.y > 0.5;
    let period = max(params.timing.x, 6.0);
    let cycles = round(3600.0 / period);
    let phase = select(0.36, fract(globals.time * (cycles / 3600.0)), moving);
    let t = phase * TAU;

    // Gentle living breath + slow angular harmonic sweep along the silhouette.
    let breath = 0.86 + 0.14 * sin(t);
    let angle = atan2(p.y, p.x);
    let wave = 0.5 + 0.5 * sin(angle * 2.0 - t);
    let glint = pow(0.5 + 0.5 * cos(angle * 3.0 + t * 2.0), 3.0) * (0.18 + 0.52 * tier_norm);

    var core_a = 0.0;
    var near_a = 0.0;
    var mid_a = 0.0;
    var far_a = 0.0;
    var shadow_a = 0.0;

    if has_tex {
        core_a = sample_alpha(euv);
        near_a = ring_blur(euv, 0.048, NEAR_WAYS);
        mid_a = ring_blur(euv, 0.115, MID_WAYS);
        far_a = ring_blur(euv, 0.205, FAR_WAYS);
        // Sculpted downward contact shadow in UI coordinates (+y is down).
        let suv = euv - vec2<f32>(0.0, 0.052);
        shadow_a = (sample_alpha(suv) * 0.45 + ring_blur(suv, 0.065, SHADOW_WAYS) * 0.55);
    } else {
        // Fallback soft heraldic diamond/shield glow for unranked or missing art.
        let r = length(p * inv_scale);
        let d_shield = (abs(p.x) * 1.15 + abs(p.y) * 0.92) * inv_scale;
        let shape = mix(r, d_shield, 0.38);
        near_a = 1.0 - smoothstep(0.20, 0.46, shape);
        mid_a = 1.0 - smoothstep(0.18, 0.62, shape);
        far_a = 1.0 - smoothstep(0.16, 0.78, shape);
        let sp = p - vec2<f32>(0.0, 0.03);
        shadow_a = 1.0 - smoothstep(0.16, 0.48, length(sp * inv_scale));
    }

    let intensity = max(params.metal.w, 0.35);
    let rim_boost = clamp(near_a - core_a * 0.30, 0.0, 1.0);
    let glow_raw = (near_a * 0.62 + mid_a * 0.52 + far_a * 0.28 + rim_boost * 0.44)
        * breath
        * intensity
        * quad_fade;
    let glow_a = clamp(glow_raw, 0.0, 0.94);
    let drop_a = clamp(shadow_a * 0.84 * quad_fade, 0.0, 0.84);

    // Rich metallic + jewel contour luminescence with subtle crystalline highlights.
    let base_glow = mix(params.metal.rgb, params.gem.rgb, 0.36 + 0.48 * wave);
    let bright_rim = mix(base_glow, vec3<f32>(1.0, 0.98, 0.92), 0.28 * rim_boost + 0.32 * glint);
    let shadow_col = vec3<f32>(0.006, 0.008, 0.018);

    // Composite luminous glow over dark drop-shadow in straight-alpha output.
    let out_a = clamp(glow_a + drop_a * (1.0 - glow_a), 0.0, 0.95);
    if out_a <= 0.001 {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
    let out_rgb = (bright_rim * glow_a + shadow_col * drop_a * (1.0 - glow_a)) / out_a;
    return vec4<f32>(out_rgb, out_a);
}
