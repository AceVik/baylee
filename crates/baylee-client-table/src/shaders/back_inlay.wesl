import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import baylee_client_table::shaders::card_common::{deck_inlay, corner_sdf};

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> design: vec4<f32>;
@group(1) @binding(1) var atlas: texture_2d<f32>;
@group(1) @binding(2) var linear_sampler: sampler;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let trim = deck_inlay(atlas, linear_sampler, in.uv, design, globals.time);
    return vec4<f32>(trim.rgb, trim.a * (1.0 - smoothstep(-0.003, 0.003, corner_sdf(in.uv))));
}
