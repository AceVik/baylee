import super::{forward_io::VertexOutput, mesh_view_bindings::view};
import super::pbr_types::{PbrInput, StandardMaterial};

fn pbr_input_from_standard_material(in: VertexOutput, is_front: bool) -> PbrInput {
    return PbrInput(
        StandardMaterial(in.color, vec4<f32>(0.0), 0.5),
        in.world_position,
        normalize(in.world_normal),
        normalize(view.world_position - in.world_position.xyz),
    );
}
