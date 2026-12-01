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

fn ring_blur(center: vec2<f32>, radius: f32, rot: f32) -> f32 {
    var acc = 0.0;
    for (var i = 0; i < 8; i += 1) {
        let ang = f32(i) * (TAU / 8.0) + rot;
        let offset = vec2<f32>(cos(ang), sin(ang)) * radius;
        acc += sample_alpha(center + offset);
    }
    return acc * 0.125;
}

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
        near_a = ring_blur(euv, 0.048, 0.0);
        mid_a = ring_blur(euv, 0.115, 0.3927);
        far_a = ring_blur(euv, 0.205, 0.1963);
        // Sculpted downward contact shadow in UI coordinates (+y is down).
        let suv = euv - vec2<f32>(0.0, 0.052);
        shadow_a = (sample_alpha(suv) * 0.45 + ring_blur(suv, 0.065, 0.25) * 0.55);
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
    let rim_boost = clamp(near_a - core_a * 0.35, 0.0, 1.0);
    let glow_raw = (near_a * 0.56 + mid_a * 0.48 + far_a * 0.26 + rim_boost * 0.34)
        * breath
        * intensity
        * quad_fade;
    let glow_a = clamp(glow_raw, 0.0, 0.92);
    let drop_a = clamp(shadow_a * 0.78 * quad_fade, 0.0, 0.78);

    // Rich metallic + jewel contour luminescence with subtle crystalline highlights.
    let base_glow = mix(params.metal.rgb, params.gem.rgb, 0.38 + 0.44 * wave);
    let bright_rim = mix(base_glow, vec3<f32>(1.0, 0.97, 0.90), 0.22 * rim_boost + 0.28 * glint);
    let shadow_col = vec3<f32>(0.006, 0.008, 0.018);

    // Composite luminous glow over dark drop-shadow in straight-alpha output.
    let out_a = clamp(glow_a + drop_a * (1.0 - glow_a), 0.0, 0.95);
    if out_a <= 0.001 {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }
    let out_rgb = (bright_rim * glow_a + shadow_col * drop_a * (1.0 - glow_a)) / out_a;
    return vec4<f32>(out_rgb, out_a);
}
