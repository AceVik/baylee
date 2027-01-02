// A video's picture: light in one texture, colours in pairs in another of half
// its size, both BT.709 between 16 and 235.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
import baylee_client_table::shaders::colour::to_linear;

struct Look {
    // How far beside its light a colour lies, and how bright the picture is.
    aside: vec4<f32>,
    // The part that is shown: where it begins, and its size.
    part: vec4<f32>,
}

@group(1) @binding(0) var<uniform> look: Look;
@group(1) @binding(1) var bright: texture_2d<f32>;
@group(1) @binding(2) var smooth_sampler: sampler;
@group(1) @binding(3) var colour: texture_2d<f32>;

// How much of this pixel lies within the node's border and its round corners,
// which are all the same. A border comes in pixels, whatever Bevy's own words
// on `border_widths` say.
fn within(in: UiVertexOutput) -> f32 {
    let border = in.border_widths.x;
    let half_size = in.size * 0.5 - border;
    let round = clamp(in.border_radius_x.x - border, 0.0, min(half_size.x, half_size.y));
    let q = abs(in.uv - 0.5) * in.size - half_size + round;
    return saturate(0.5 + round - length(max(q, vec2<f32>(0.0))) - min(max(q.x, q.y), 0.0));
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let at = look.part.xy + in.uv * look.part.zw;
    let light = textureSampleLevel(bright, smooth_sampler, at, 0.0).r;
    let pair = textureSampleLevel(colour, smooth_sampler, at + vec2<f32>(look.aside.x, 0.0), 0.0).rg;
    let y = (light - 16.0 / 255.0) * (255.0 / 219.0);
    let c = (pair - 128.0 / 255.0) * (255.0 / 224.0);
    let rgb = vec3<f32>(y + 1.5748 * c.y, y - 0.18733 * c.x - 0.46812 * c.y, y + 1.8556 * c.x);
    return vec4<f32>(to_linear(saturate(rgb) * look.aside.y), within(in));
}
