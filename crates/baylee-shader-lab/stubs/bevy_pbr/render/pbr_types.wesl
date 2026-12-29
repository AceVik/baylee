// Only what our surfaces set before Bevy lights them.
struct StandardMaterial {
    base_color: vec4<f32>,
    emissive: vec4<f32>,
    perceptual_roughness: f32,
}
struct PbrInput {
    material: StandardMaterial,
    world_position: vec4<f32>,
    N: vec3<f32>,
    V: vec3<f32>,
}
