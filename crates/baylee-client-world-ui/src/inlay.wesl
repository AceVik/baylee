// Reuse the portrait plaque. The endcaps retain the original proportions.
// Only the unadorned centre stretches, and the bottom dissolves into the world.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
@group(1) @binding(0) var plate: texture_2d<f32>;
@group(1) @binding(1) var finish: sampler;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let edge = min(in.uv.x, 1.0-in.uv.x);
    let extent = min(0.48, 0.75 * in.size.y / max(1.0,in.size.x));
    let cap = min(edge / extent,1.0) * 0.25;
    let centre = max(edge-extent,0.0) * 0.25/(0.5-extent);
    let u = select(cap+centre,1.0-cap-centre,in.uv.x>0.5);
    let v = in.uv.y * 0.84 + 0.013;
    let metal = textureSample(plate,finish,vec2<f32>(u,v));
    let fade = 1.0-smoothstep(0.74,1.06,in.uv.y);
    return vec4<f32>(metal.rgb,metal.a*fade*0.94);
}
