import super::pbr_types::PbrInput;

// Bevy's lighting is not ours to count: the colours pass through, and what
// feeds them stays alive.
fn apply_pbr_lighting(in: PbrInput) -> vec4<f32> {
    let facing = max(dot(in.N, in.V), 0.0) * in.material.perceptual_roughness;
    return in.material.base_color * facing + in.material.emissive;
}
fn main_pass_post_lighting_processing(in: PbrInput, color: vec4<f32>) -> vec4<f32> {
    return color;
}
