// A video's picture: light in one texture, colours in pairs in another of half
// its size, both BT.709 between 16 and 235.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import baylee_client_table::shaders::colour::to_linear;

@group(1) @binding(0) var<uniform> aside: vec4<f32>;
@group(1) @binding(1) var bright: texture_2d<f32>;
@group(1) @binding(2) var smooth_sampler: sampler;
@group(1) @binding(3) var colour: texture_2d<f32>;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let light = textureSampleLevel(bright, smooth_sampler, in.uv, 0.0).r;
    let pair = textureSampleLevel(colour, smooth_sampler, in.uv + vec2<f32>(aside.x, 0.0), 0.0).rg;
    let y = (light - 16.0 / 255.0) * (255.0 / 219.0);
    let c = (pair - 128.0 / 255.0) * (255.0 / 224.0);
    let rgb = vec3<f32>(y + 1.5748 * c.y, y - 0.18733 * c.x - 0.46812 * c.y, y + 1.8556 * c.x);
    return vec4<f32>(to_linear(saturate(rgb)), 1.0);
}
