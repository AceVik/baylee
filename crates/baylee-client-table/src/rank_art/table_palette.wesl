import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct PaletteParams {
    trim: vec4<f32>,
    signals: vec3<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> params: PaletteParams;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let px = min(uv, 1.0 - uv) * in.size;
    let edge = min(px.x, px.y);
    let corner = length(max(vec2<f32>(5.0) - px, vec2<f32>(0.0)));
    let mask = 1.0 - smoothstep(4.5, 5.5, corner);
    let richness = params.trim.w;
    let metal = select(vec3<f32>(0.16, 0.22, 0.32), params.trim.xyz, richness > 0.0);
    let plane = mix(vec3<f32>(0.013, 0.022, 0.040), vec3<f32>(0.026, 0.038, 0.062), uv.y);
    let frame = 1.0 - smoothstep(0.7, 1.6, edge);
    let relief = (1.0 - smoothstep(0.6, 1.7, abs(edge - 3.0))) * richness;
    let corner_lace = (1.0 - smoothstep(3.0, 27.0, px.x + px.y)) * relief;
    let clock = globals.time * params.signals.z;
    let ray = pow(max(0.0, cos(6.2831853 * (uv.x - clock / 6.0))), 5.0);
    let pulse = 0.66 + 0.34 * cos(6.2831853 * clock / 2.4);
    let turn = params.signals.x * (0.32 + ray * 0.45) * exp(-px.y * 0.21) * (1.0 - uv.y);
    let priority = params.signals.y * pulse * exp(-px.x * 0.26) * 0.42;
    let color = plane + metal * (0.10 * richness + frame * (0.45 + 0.18 * richness) + relief * 0.18 + corner_lace * 0.45)
        + vec3<f32>(1.0, 0.70, 0.35) * turn + vec3<f32>(0.18, 0.77, 0.91) * priority;
    return vec4<f32>(color, mask * 0.94);
}
