// The glass deepens behind the icons, then falls away to the ground.
// Coordinates in bar heights keep the curved shoulders resolution independent.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;
@group(1) @binding(0) var<uniform> alloy: vec4<f32>;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let h = max(1.0, in.size.y);
    let x = min(in.uv.x, 1.0-in.uv.x) * in.size.x / h;
    let y = in.uv.y;
    let aa = 0.85 / h;
    let curve = 0.24 * (1.0-smoothstep(0.0, 0.48, x));
    let d = y - curve;
    let fade = smoothstep(0.01,0.36,x);
    let glow = exp(-7.0*abs(d-0.06));
    let mist = smoothstep(0.0,0.065,d) * (1.0-smoothstep(0.78,1.08,y));
    let glass = mix(vec3<f32>(0.006,0.011,0.022),vec3<f32>(0.047,0.095,0.12),glow);
    let ridge = min(abs(d-0.032)-0.007,abs(d-0.061)-0.003);
    let gold = (1.0-smoothstep(-aa,aa,ridge)) * (0.62+0.18*cos(x*3.1));
    let light = alloy.rgb * (0.86+0.14*cos(4.0*x));
    return vec4<f32>(mix(glass,light,gold),fade*max(gold,mist*0.86));
}
