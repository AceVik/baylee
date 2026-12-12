import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct PaletteParams {
    trim: vec4<f32>,
    metal: vec4<f32>,
    signals: vec3<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: PaletteParams;
@group(1) @binding(1) var engraving: texture_2d<f32>;
@group(1) @binding(2) var linear_sampler: sampler;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let px = min(uv, 1.0 - uv) * in.size;
    let local = px / max(in.size.y, 1.0);
    let medallion = length(local - vec2<f32>(0.5));
    let bridge = min(local.x - 0.5, local.y - 0.05);
    let edge = max(0.467 - medallion, bridge);
    let aa = max(fwidth(edge), 0.002);
    let mask = smoothstep(-aa, aa, edge);
    let tile = params.trim.x;
    let origin = vec2<f32>(tile % 8.0, floor(tile / 8.0)) * vec2<f32>(256.0, 128.0);
    // Only the straight wire at the inner edge of the mounting stretches.
    let point = vec2<f32>(128.5, 0.5) + min(local * 127.0, vec2<f32>(126.0, 64.0));
    let art = textureSample(engraving, linear_sampler, (origin + point) / vec2<f32>(2048.0, 640.0));
    let clock = globals.time * params.signals.z;
    let period = params.trim.y;
    let glint = pow(max(0.0, cos(6.2831853 * (clock / max(period, 1.0) - uv.x))), 14.0);
    let sheen = select(0.0, glint * (0.30 + params.trim.w * 0.38), period > 0.0);
    let frame = 1.0 - smoothstep(0.005, 0.04, abs(edge));
    let plane = mix(vec3<f32>(0.023, 0.043, 0.070), vec3<f32>(0.005, 0.010, 0.023), uv.y);
    let base = plane + params.metal.rgb * (0.011 * params.trim.w + 0.38 * frame);
    let ray = pow(max(0.0, cos(6.2831853 * (uv.x - clock / 6.0))), 5.0);
    let pulse = 0.66 + 0.34 * cos(6.2831853 * clock / 2.4);
    let turn = params.signals.x * (0.18 + ray * 0.46) * exp(-abs(uv.y - 0.06) * 20.0);
    let priority = params.signals.y * pulse * exp(-abs(medallion - 0.42) * 19.0) * 0.60;
    let color = mix(base, art.rgb * (1.0 + sheen), art.a)
        + vec3<f32>(1.0, 0.70, 0.35) * turn + vec3<f32>(0.18, 0.77, 0.91) * priority;
    return vec4<f32>(color, max(art.a, mask * 0.97));
}
