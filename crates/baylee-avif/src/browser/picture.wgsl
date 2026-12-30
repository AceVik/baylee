// One decoded picture of a film, pixel for pixel, into a texture of its size.
// The browser has made RGB of it already; the target writes sRGB, so the
// encoding it carries is taken off first.

@group(0) @binding(0) var picture: texture_external;

@vertex
fn corner(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let at = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(at * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn pixel(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let coded = textureLoad(picture, vec2<u32>(at.xy)).rgb;
    let low = coded / 12.92;
    let high = pow((coded + 0.055) / 1.055, vec3<f32>(2.4));
    return vec4<f32>(select(high, low, coded <= vec3<f32>(0.04045)), 1.0);
}
