// Rounded smoked metal with a fine upper rim, fading into the lower edge.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
@group(1) @binding(0) var plate: texture_2d<f32>;
@group(1) @binding(1) var finish: sampler;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let r = in.size.y * 0.43;
    let q = vec2<f32>(min(uv.x,1.0-uv.x),uv.y) * in.size;
    let d = length(max(vec2<f32>(r)-q,vec2<f32>(0.0)))-r;
    let grain = textureSample(plate,finish,vec2<f32>(0.23+uv.x*0.54,0.14+uv.y*0.72));
    let iron = grain.rgb*0.46 + vec3<f32>(0.003,0.008,0.015);
    let rim = smoothstep(-2.2,-0.5,d);
    let fade = 1.0-smoothstep(0.77,1.08,uv.y);
    return vec4<f32>(mix(iron,vec3<f32>(0.31,0.22,0.12),rim), (1.0-smoothstep(-1.0,0.0,d))*fade*0.91);
}
