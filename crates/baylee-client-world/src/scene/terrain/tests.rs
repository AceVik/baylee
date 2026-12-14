//! Validate the authored WESL body against the subset of Bevy's forward
//! PBR interface it consumes. The integration run resolves Bevy's imports.

#[test]
fn forward_pass_validates_without_a_gpu() {
    let prelude = "
struct VertexOutput {
    @location(0) world_position: vec4<f32>,
    @location(5) color: vec4<f32>,
}
struct FragmentOutput { @location(0) color: vec4<f32> }
struct Material {
    base_color: vec4<f32>,
    emissive: vec4<f32>,
    perceptual_roughness: f32,
}
struct PbrInput {
    material: Material,
    N: vec3<f32>,
    V: vec3<f32>,
    world_position: vec4<f32>,
}
struct Globals { time: f32 }
@group(0) @binding(11) var<uniform> globals: Globals;
fn pbr_input_from_standard_material(v: VertexOutput, f: bool) -> PbrInput { return PbrInput(); }
fn apply_pbr_lighting(p: PbrInput) -> vec4<f32> { return p.material.base_color; }
fn main_pass_post_lighting_processing(p: PbrInput, c: vec4<f32>) -> vec4<f32> { return c; }
";
    let (_, body) = include_str!("surface.wesl").split_once(';').unwrap();
    let source = format!(
        "{prelude}{}",
        body.replace("constants::MATERIAL_BIND_GROUP", "3")
    );
    let module = naga::front::wgsl::parse_str(&source)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .expect("terrain and river shader");
}
