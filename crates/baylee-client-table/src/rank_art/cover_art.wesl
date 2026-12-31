import bevy_ui_render::ui_vertex_output::UiVertexOutput;

@group(1) @binding(0) var first: texture_2d<f32>;
@group(1) @binding(1) var linear_sampler: sampler;
@group(1) @binding(2) var second: texture_2d<f32>;
@group(1) @binding(3) var<uniform> split: f32;

// Art crops have their own aspect ratio. Keep each subject centred in its part.
fn fit(uv: vec2<f32>, size: vec2<f32>, dims: vec2<u32>) -> vec2<f32> {
    let k = size / vec2<f32>(dims);
    return (uv - 0.5) * k / max(k.x, k.y) + 0.5;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let offset = vec2<f32>(0.21 * split, 0.0);
    let a = textureSample(first, linear_sampler, fit(uv + offset, in.size, textureDimensions(first)));
    let b = textureSample(second, linear_sampler, fit(uv - offset, in.size, textureDimensions(second)));
    let seam = smoothstep(0.45, 0.55, uv.x + 0.37 * (uv.y - 0.5));
    let picture = mix(a.rgb, b.rgb, seam * split);
    let light = (0.25 + 0.75 * uv.x) * (1.0 - 0.85 * smoothstep(0.3, 0.98, uv.y));
    let luminance = dot(picture, vec3<f32>(0.2126, 0.7152, 0.0722));
    // Preserve detail in shadows while limiting even pure white beneath small type.
    // Nothing small is written in the upper right: there the picture may shine.
    let open = smoothstep(0.35, 1.0, uv.x) * (1.0 - smoothstep(0.08, 0.5, uv.y));
    let brightness = (0.037 + 0.061 * light + 0.17 * open) / (luminance + 0.085 + 0.1 * open);
    let edge = min(uv, 1.0 - uv) * in.size;
    let r = in.size.y * 0.06;
    let mask = smoothstep(-0.5, 0.5, r - length(max(vec2<f32>(0.0), r - edge)));
    return vec4<f32>(picture * brightness, mask);
}
