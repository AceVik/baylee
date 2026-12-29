// The table's scene, drawn smaller than the window, brought to the window's
// size (`scenepass.rs`). The interface is drawn over it at full size.

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var between: sampler;

@fragment
fn fragment(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    return textureSampleLevel(scene, between, uv, 0.0);
}
